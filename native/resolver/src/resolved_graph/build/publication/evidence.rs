//! Preserve the provider separately from the selected field and signature method.
use super::*;

impl<'a> Builder<'_, 'a> {
    pub(in crate::resolved_graph::build) fn evidence_members(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        owner: usize,
        node: usize,
        declarations: &mut Vec<usize>,
        delayed: &mut Vec<(SymbolId, EnvironmentId, usize, usize)>,
    ) -> Result<(), Error> {
        let Some(scope) = self.session.core.symbol(id).members() else {
            return Ok(());
        };
        let members: Vec<_> = self
            .session
            .core
            .names(scope)
            .iter()
            .map(|(_, id)| id)
            .collect();
        for member in members {
            let kind = self.session.core.symbol(member).kind();
            let edge = self.retained.relationships.get(&(member, env)).cloned();
            let view = match (self.nodes[node].kind, kind) {
                (Kind::Context, Kind::Field) if edge.is_some() => View::Base,
                (Kind::Context, Kind::Field) => {
                    let t = self
                        .retained
                        .types
                        .get(&(member, env))
                        .copied()
                        .ok_or_else(|| self.unsupported(member, "missing checked context field"))?;
                    let Target::Declaration(declared_type) =
                        self.selected_target(t, member, owner)?
                    else {
                        return Err(self.unsupported(member, "expected context field type"));
                    };
                    View::Field { declared_type }
                }
                (Kind::Signature, Kind::Method)
                    if self
                        .session
                        .core
                        .symbol(member)
                        .origin
                        .node()
                        .is_some_and(|n| first_text(n) == Some("function")) =>
                {
                    View::Base
                }
                _ => continue,
            };
            let child = self.append(member, view);
            if let Some(edge) = edge {
                self.retained
                    .relationship_fields
                    .push((child, owner, member, edge));
            }
            let mut path = self.nodes[node].path.clone();
            path.push(self.nodes[child].name.clone());
            self.nodes[child].path = path;
            self.nodes[child].context = Context {
                role: "owned_member",
                identity_owner: Some(node),
                definition: self.header(member),
                ..Context::default()
            };
            declarations.push(child);
            if kind == Kind::Field {
                let View::Type { fields } = &mut self.nodes[node].view else {
                    return Err(self.unsupported(member, "missing context shape"));
                };
                fields.push(child);
            } else {
                delayed.push((member, env, owner, child));
            }
            self.owned.insert((member, owner), child);
        }
        Ok(())
    }

    pub(super) fn evidence_path(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        dest: usize,
        expr: &mut Expr,
    ) -> Result<bool, Error> {
        let mut shape = match self.nodes[dest].view {
            View::Field { declared_type }
                if matches!(self.nodes[dest].kind, Kind::Host | Kind::Member) =>
            {
                declared_type
            }
            _ if self.nodes[dest].kind == Kind::Context => dest,
            _ => return Ok(false),
        };
        let key = (id, env, std::ptr::from_ref(at) as usize);
        if let Some(&(field, false)) = self.retained.projections.get(&key) {
            let label = &self.session.core.symbol(field).name;
            let child = field_path(&self.nodes, shape, std::slice::from_ref(label))
                .ok_or_else(|| self.unsupported(id, "missing provider field"))?;
            let View::Field { declared_type } = self.nodes[child].view else {
                return Err(self.unsupported(id, "untyped provider field"));
            };
            shape = declared_type;
            expr.children[1].link = Link::Name(child);
        }
        for (pos, part) in nodes(at).enumerate() {
            if let Some(&(method, _)) =
                self.retained
                    .calls
                    .get(&(id, env, std::ptr::from_ref(part) as usize))
            {
                let provider = self.nodes[shape]
                    .context
                    .identity_owner
                    .ok_or_else(|| self.unsupported(method, "missing signature provider"))?;
                let target = *self
                    .owned
                    .get(&(method, provider))
                    .ok_or_else(|| self.unsupported(method, "missing checked method"))?;
                if self.nodes[target].context.identity_owner != Some(shape) {
                    return Err(self.unsupported(id, "inconsistent method receiver"));
                }

                expr.children[0].link = Link::Name(dest);
                let args = nodes(part)
                    .enumerate()
                    .map(|(k, arg)| {
                        let label = after_token(arg, "=")
                            .and_then(|_| first_text(arg))
                            .map(str::to_owned);
                        (label, vec![pos, k, nodes(arg).count() - 1])
                    })
                    .collect();
                expr.link = Link::Call(target, args);
                return Ok(true);
            }
        }
        expr.ty = Some(shape);
        Ok(true)
    }
}
