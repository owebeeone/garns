//! Mandatory failed operations remain separate checks. Their conjunction is
//! decided only for a consumer, never by joining canonical evidence tokens.
use super::*;

impl Session<'_> {
    pub(in crate::templates) fn retain_required_failure(
        &mut self,
        first: &mut UseFailure,
        later: &UseFailure,
    ) {
        if first.cause == later.cause
            || matches!(
                (first.cause, later.cause),
                (FailureCause::Ordinary(_), FailureCause::Ordinary(_))
            )
        {
            return;
        }
        self.uses.evidence_steps += 1;
        let id = ZipUseId(self.zip_failures.uses.len());
        self.zip_failures
            .uses
            .push(ZipUse::Required(Rc::new([first.clone(), later.clone()])));
        self.zip_failures.lengths.push(0);
        first.cause = FailureCause::Zip(id);
    }

    pub(super) fn abstract_check(
        &mut self,
        check: &UseFailure,
        seed: u32,
        depth: usize,
    ) -> Result<CheckRecipe> {
        self.store.frame(depth)?;
        self.uses.evidence_steps += 1;
        let cause = match check.cause {
            FailureCause::Zip(id) => {
                CheckCause::Zip(self.abstract_zip_failure_at(id, seed, depth + 1)?)
            }
            FailureCause::Ordinary(evidence) => {
                let markers = std::mem::take(&mut self.guard_proofs.seeds[seed as usize].markers);
                let result = self.abstract_guard_proof(evidence, &markers, &mut map(), depth + 1);
                self.guard_proofs.seeds[seed as usize].markers = markers;
                CheckCause::Ordinary(result?)
            }
        };
        Ok(CheckRecipe {
            diagnostic: check.diagnostic.clone(),
            cause,
        })
    }

    fn project_check(
        &mut self,
        check: &CheckRecipe,
        caller: ProjectionCaller,
        depth: usize,
    ) -> Result<UseFailure> {
        self.store.frame(depth)?;
        self.uses.evidence_steps += 1;
        let cause =
            match check.cause {
                CheckCause::Zip(id) => self.project_zip_failure(id, caller),
                CheckCause::Ordinary(recipe) => FailureCause::Ordinary(
                    self.instantiate_guard_proof(recipe, caller, &mut map(), depth + 1)?,
                ),
            };
        Ok(UseFailure {
            diagnostic: check.diagnostic.clone(),
            cause,
        })
    }

    fn required_recipe_checks(
        &mut self,
        id: ZipRecipeId,
        depth: usize,
    ) -> Result<Option<Rc<[CheckRecipe; 2]>>> {
        self.store.frame(depth)?;
        self.uses.evidence_steps += 1;
        if let Some(checks) = self.zip_failures.required_recipes.get(&id) {
            return Ok(checks.clone());
        }
        let checks = match self.zip_failures.recipes[id.0].clone() {
            ZipRecipe::Facts(_) => None,
            ZipRecipe::Required(checks) => Some(checks),
            ZipRecipe::Rebased {
                source,
                caller,
                seed,
            } => {
                if let Some(checks) = self.required_recipe_checks(source, depth + 1)? {
                    let first = self.project_check(&checks[0], caller, depth + 1)?;
                    let later = self.project_check(&checks[1], caller, depth + 1)?;
                    Some(Rc::new([
                        self.abstract_check(&first, seed, depth + 1)?,
                        self.abstract_check(&later, seed, depth + 1)?,
                    ]))
                } else {
                    None
                }
            }
        };
        self.zip_failures
            .required_recipes
            .insert(id, checks.clone());
        Ok(checks)
    }

    pub(super) fn required_use_checks(
        &mut self,
        id: ZipUseId,
        depth: usize,
    ) -> Result<Option<Rc<[UseFailure; 2]>>> {
        self.store.frame(depth)?;
        self.uses.evidence_steps += 1;
        if let Some(checks) = self.zip_failures.required_uses.get(&id) {
            return Ok(checks.clone());
        }
        let checks = match self.zip_failures.uses[id.0].clone() {
            ZipUse::Facts(_) => None,
            ZipUse::Required(checks) => Some(checks),
            ZipUse::Projected { recipe, caller } => {
                if let Some(checks) = self.required_recipe_checks(recipe, depth + 1)? {
                    Some(Rc::new([
                        self.project_check(&checks[0], caller, depth + 1)?,
                        self.project_check(&checks[1], caller, depth + 1)?,
                    ]))
                } else {
                    None
                }
            }
        };
        self.zip_failures.required_uses.insert(id, checks.clone());
        Ok(checks)
    }

    /// At an owning boundary select the first hard diagnostic, preserving the
    /// complete carrier until the boundary explicitly closes it.
    pub(in crate::templates) fn failure_for_caller(
        &mut self,
        mut error: UseFailure,
        token: Token,
    ) -> Result<UseFailure> {
        let mut pending = vec![(error.clone(), 0)];
        while let Some((check, depth)) = pending.pop() {
            self.store.frame(depth)?;
            self.uses.evidence_steps += 1;
            if let FailureCause::Zip(id) = check.cause
                && let Some(checks) = self.required_use_checks(id, depth + 1)?
            {
                pending.push((checks[1].clone(), depth + 1));
                pending.push((checks[0].clone(), depth + 1));
                continue;
            }
            if !self.failure_can_reject(check.diagnostic.code, check.cause, token)? {
                error.diagnostic = check.diagnostic;
                break;
            }
        }
        Ok(error)
    }
}
