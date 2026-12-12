//! probe_sources.rs:216–308. Producer paths follow the detailed R1–R21
//! evidence, §3.2. The only owner at Choose[Present] is its formal M.
use super::*;

const LINE_3: Issue = Requirement(Some(3));

#[track_caller]
fn choose(db: &mut Db, failure: &Cause, bindings: impl IntoIterator<Item = (Path, Use)>) {
    let site = db.site(bindings);
    let projected = db.project(site, failure);
    assert_eq!(projected, Cause::one(LINE_3, Dep::default()));
    boundary(db, &projected, &[M], false, LINE_3);
}

fn missing(db: &mut Db, x: Path, member: &'static str) -> Cause {
    let lookup = Cause::one(MemberAt(member), db.atom(x, Member));
    requirement(db, &lookup, &[X], &[(x, Member)], Some(3))
}

#[test]
fn d9_01_need_missing() {
    let db = &mut Db::default();
    let x = db.path(Root(X));
    let need = missing(db, x, "X.Key");
    choose(db, &need, [(x, Use::default())]);
}

#[test]
fn d9_02_key_alias_takes_first_expanded_argument() {
    let db = &mut Db::default();
    let [x, xs] = roots(db, [X, A]);
    let first = db.path(Element(xs, 0));
    let alias = Cause::one(MemberAt("X.Key"), db.atom(x, Member));
    let supplied = formal(db, first);
    let key = db.site([(x, supplied)]);
    let lookup = db.project(key, &alias);
    let need = requirement(db, &lookup, &[A], &[(first, Member)], Some(3));
    choose(db, &need, [(first, Use::default())]);
}

#[test]
fn d9_03_need_omitted_default() {
    let db = &mut Db::default();
    let x = db.path(Root(X));
    let need = missing(db, x, "X.Key");
    // R4. Missing is formed in the callee, with no preceding bindings.
    let prefix = db.site([]);
    let default = db.project(prefix, &Use::default());
    choose(db, &need, [(x, default)]);
}

#[test]
fn d9_04_container_alias_reads_y() {
    let db = &mut Db::default();
    let [x, y, m] = roots(db, [X, Y, M]);
    let body = Cause::one(MemberAt("Y.Key"), db.atom(y, Member));
    let [left, right] = [A, Y].map(|id| db.path(Binding(x, id)));
    let receiver_y = formal(db, right);
    let receiver = db.site([(y, receiver_y)]);
    let lookup = db.project(receiver, &body);
    let need = requirement(db, &lookup, &[X], &[(right, Member)], Some(3));
    let input = formal(db, m);
    choose(db, &need, [(left, input), (right, Use::default())]);
}

#[test]
fn d9_05_absent_reads_the_container_choice() {
    let db = &mut Db::default();
    let [x, m] = roots(db, [X, M]);
    let need = missing(db, x, "X.Absent");
    let container = application(db.atom(m, Value), Dep::default());
    atoms(db, container[Value], &[(m, Value)]);
    choose(db, &need, [(x, container)]);
}

#[test]
fn d9_06_true_support_only_contributes_to_validity() {
    let db = &mut Db::default();
    let [x, n, m] = roots(db, [X, N, M]);
    let key = db.atom(x, Member);
    let supports = fields([(Value, key), (Validity, key)]);
    let positive = fields([(Value, db.atom(n, Value))]);
    let operands = [
        Operand::<Issue>::Known(true, supports),
        Operand::Known(false, positive),
    ];
    let Operand::Known(false, guard) = db.decisive(Boolean::And, operands) else {
        panic!("expected a false conjunction")
    };
    atoms(db, guard[Value], &[(n, Value)]);
    atoms(db, guard[Validity], &[(x, Member)]);
    let input = formal(db, m);
    let bindings = [(x, input), (n, Use::default())]; // Need[M, -1]
    let site = db.site(bindings);
    let at_choose = db.project(site, &guard);
    atoms(db, at_choose[Validity], &[(m, Member)]);
    choose(db, &Cause::one(LINE_3, guard[Value]), bindings);
}

#[test]
fn d9_07_view_ignores_its_second_formal() {
    let db = &mut Db::default();
    let [t, argument, ignore, m] = roots(db, [X, A, B, M]);
    let need = missing(db, t, "T.Key");
    let input = formal(db, m);
    let view = db.site([(argument, Use::default()), (ignore, input)]);
    let body = formal(db, argument); // View[T, Ignore] = T
    let result = db.project(view, &body);
    assert_eq!(result, Use::default());
    choose(db, &need, [(t, result)]);
}

#[test]
fn d9_08_member_view_uses_only_receiver_member() {
    let db = &mut Db::default();
    let [t, m] = roots(db, [X, M]);
    let need = missing(db, t, "T.Key");
    let types = application(db.atom(m, Value), Dep::default());
    let view = db.join(Use::default(), fields([(Member, types[Member])]));
    assert_ne!(types[Value], view[Member]);
    choose(db, &need, [(t, view)]);
}

// R9. Both spellings select with a literal zero and read the same two facts.
fn indexed_need(db: &mut Db, xs: Path, first: Path, line: u32) -> Cause {
    let shape = db.atom(xs, Shape);
    let selected = db.union(shape, Dep::default());
    let element = formal(db, first);
    let result = db.join(element, fields([(Member, selected)]));
    let lookup = Cause::one(MemberAt("first.Key"), result[Member]);
    requirement(
        db,
        &lookup,
        &[X],
        &[(first, Member), (xs, Shape)],
        Some(line),
    )
}

fn written_pair() {
    let db = &mut Db::default();
    let [xs, m] = roots(db, [X, M]);
    let [first, second] = [0, 1].map(|i| db.path(Element(xs, i)));
    let need = indexed_need(db, xs, first, 3);
    let input = formal(db, m);
    let pair = fields([(Value, input[Value])]); // [Missing, M] has written shape
    choose(
        db,
        &need,
        [(xs, pair), (first, Use::default()), (second, input)],
    );
}

#[test]
fn d9_09_pack_index() {
    written_pair();
}

#[test]
fn d9_10_pack_element_builtin() {
    written_pair();
}

#[test]
fn d9_11_empty_written_pack() {
    let db = &mut Db::default();
    let xs = db.path(Root(X));
    let length = fields([(Value, db.atom(xs, Shape))]); // R8
    atoms(db, length[Value], &[(xs, Shape)]);
    choose(
        db,
        &Cause::one(LINE_3, length[Value]),
        [(xs, Use::default())],
    );
}

#[test]
fn d9_12_need_through_drop_then_peel() {
    let db = &mut Db::default();
    let [xs, tail, peel, m] = roots(db, [X, Y, Z, M]);
    let first = db.path(Element(xs, 0));
    let need = indexed_need(db, xs, first, 2);
    let head = db.path(Element(tail, 0));
    let forwarded = [tail, head].map(|p| formal(db, p));
    let in_drop = db.site([(xs, forwarded[0]), (first, forwarded[1])]);
    let drop = db.project(in_drop, &need);
    let cause = db.causes(&drop);
    assert_eq!(drop, Cause::one(Requirement(Some(2)), cause));
    atoms(db, cause, &[(tail, Shape), (head, Member)]);
    let slice = db.path(InputPath::Slice(peel, 1, 3));
    let middle = db.path(Element(slice, 0));
    let [left, right] = [0, 2].map(|i| db.path(Element(peel, i)));
    assert_eq!(middle, db.path(Element(peel, 1)));
    let uses = [peel, middle].map(|p| formal(db, p));
    let in_peel = db.site([(tail, uses[0]), (head, uses[1])]);
    let probe = db.project(in_peel, &drop);
    let peel_failure = requirement(
        db,
        &probe,
        &[Z],
        &[(peel, Shape), (middle, Member)],
        Some(3),
    );
    let input = formal(db, m);
    let pack = fields([(Value, input[Value])]);
    choose(
        db,
        &peel_failure,
        [
            (peel, pack),
            (left, input),
            (middle, Use::default()),
            (right, input),
        ],
    );
}

#[test]
fn d9_13_need_owns_inherited_y_which_comes_from_outer() {
    let db = &mut Db::default();
    let [x, y, z, m] = roots(db, [X, Y, Z, M]);
    let lookup = Cause::one(MemberAt("Y.Key"), db.atom(y, Member));
    let need = requirement(db, &lookup, &[X, Y, Z], &[(y, Member)], Some(3));
    let input = formal(db, m);
    let inner = db.site([(z, input)]);
    let ambient = db.project(inner, &need);
    assert_eq!(ambient, need);
    choose(db, &ambient, [(x, input), (y, Use::default())]);
}

#[test]
fn d9_14_list_index_combines_position_and_shape() {
    let db = &mut Db::default();
    let [items, m] = roots(db, [X, M]);
    let [first, second] = [0, 1].map(|i| db.path(Element(items, i)));
    let value = db.atom(first, Value);
    let shape = db.atom(items, Shape);
    let comparison = db.union(value, shape);
    atoms(db, comparison, &[(first, Value), (items, Shape)]);
    let member = fields([(Value, db.atom(m, Member))]); // M.N
    choose(
        db,
        &Cause::one(LINE_3, comparison),
        [(items, member), (first, Use::default()), (second, member)],
    );
}

// R19. Bind the matcher's deciding path/facet pairs to the arguments of
// Selected. Each such call below reads a closed choice despite M nearby.
fn choice(db: &mut Db, facts: &[Atom], site: Site) -> Dep {
    let mut decision = Dep::default();
    for &(path, facet) in facts {
        let item = db.atom(path, facet);
        decision = db.union(decision, item);
    }
    atoms(db, decision, facts);
    let projected = db.project(site, &decision);
    atoms(db, projected, &[]);
    projected
}

#[test]
fn d9_15_capture_b_reads_selected_y() {
    let db = &mut Db::default();
    let [x, left, y, b, m] = roots(db, [X, A, Y, B, M]);
    let input = formal(db, m);
    let selected = db.site([(left, input), (y, Use::default())]);
    let decision = choice(db, &[(left, Kind), (y, Kind)], selected);
    let capture_path = formal(db, y);
    let capture = db.project(selected, &capture_path);
    assert_eq!(capture, Use::default());
    let member = db.path(Binding(x, B));
    let in_need = formal(db, member);
    let receiver = db.site([(b, in_need)]);
    let alias = Cause::one(MemberAt("B.Key"), db.atom(b, Member));
    let lookup = db.project(receiver, &alias);
    let need = requirement(db, &lookup, &[X], &[(member, Member)], Some(3));
    choose(
        db,
        &need,
        [(x, application(input[Value], decision)), (member, capture)],
    );
}

#[test]
fn d9_16_repeated_capture_matches_integer_integer() {
    let db = &mut Db::default();
    let [x, left, right, ignore, m] = roots(db, [X, A, B, C, M]);
    let input = formal(db, m);
    let selected = db.site([
        (left, Use::default()),
        (right, Use::default()),
        (ignore, input),
    ]);
    let pairs = [
        (left, Kind),
        (left, Value),
        (right, Kind),
        (right, Value),
        (ignore, Kind),
    ];
    let decision = choice(db, &pairs, selected);
    let need = missing(db, x, "X.Key");
    choose(db, &need, [(x, application(input[Value], decision))]);
}

#[test]
fn d9_17_rejected_head_reads_only_first_kind() {
    let db = &mut Db::default();
    let [x, xs, m] = roots(db, [X, A, M]);
    let [first, second] = [0, 1].map(|i| db.path(Element(xs, i)));
    let input = formal(db, m);
    let selected = db.site([(first, Use::default()), (second, input)]);
    let decision = choice(db, &[(first, Kind)], selected);
    let need = missing(db, x, "X.Key");
    choose(db, &need, [(x, application(input[Value], decision))]);
}

#[test]
fn d9_18_repeated_capture_mismatch_reads_integer_text() {
    let db = &mut Db::default();
    let [x, left, right, ignore, m] = roots(db, [X, A, B, C, M]);
    let input = formal(db, m);
    let selected = db.site([
        (left, Use::default()),
        (right, Use::default()),
        (ignore, input),
    ]);
    let decision = choice(db, &[(left, Value), (right, Value)], selected);
    let need = missing(db, x, "X.Key");
    choose(db, &need, [(x, application(input[Value], decision))]);
}

#[test]
fn d9_19_holder_family_and_argument_kind() {
    let db = &mut Db::default();
    let [selected_item, item, m] = roots(db, [A, X, M]);
    let [head, family] = [selected_item, item].map(|p| db.path(Family(p)));
    let argument = db.path(Argument(selected_item, 0));
    let binding = db.path(Binding(item, Y));
    let family_use = fields([(Value, db.atom(family, Value))]);
    let child = fields([(Kind, db.atom(binding, Kind))]);
    let inside_need = db.site([(head, family_use), (argument, child)]);
    let family_fact = db.atom(head, Value);
    let kind = db.atom(argument, Kind);
    let decision = db.union(family_fact, kind);
    atoms(db, decision, &[(head, Value), (argument, Kind)]);
    let lookup = Cause::one(
        MemberAt("Selected[Item].Key"),
        db.project(inside_need, &decision),
    );
    let need = requirement(
        db,
        &lookup,
        &[X],
        &[(family, Value), (binding, Kind)],
        Some(3),
    );
    let input = formal(db, m);
    atoms(db, input[Kind], &[]);
    choose(db, &need, [(family, Use::default()), (binding, input)]);
}

#[test]
fn d9_20_wrapped_list_capture_and_receiver() {
    let db = &mut Db::default();
    let [item, selected_item, m] = roots(db, [X, A, M]);
    let target = db.path(Target(selected_item));
    let list = db.path(Family(target));
    let argument = db.path(Argument(target, 0));
    let ignore = db.path(Binding(selected_item, C));
    let input = formal(db, m);
    let wrapped = db.site([
        (list, Use::default()),
        (argument, Use::default()),
        (ignore, input),
    ]);
    let decision = choice(db, &[(list, Value), (argument, Kind)], wrapped);
    let captured = formal(db, argument);
    let integer = db.project(wrapped, &captured);
    assert_eq!(integer, Use::default());
    // Specialization's member alias Item = X. Bind X through the
    // receiver before joining the receiver's own member choice (R2).
    let capture = db.path(Root(B));
    let binding = db.path(Binding(item, B));
    let bound = formal(db, binding);
    let site = db.site([(capture, bound)]);
    let body = formal(db, capture);
    let alias = db.project(site, &body);
    atoms(db, alias[Member], &[(binding, Member)]);
    let receiver = fields([(Member, db.atom(item, Member))]);
    let member = db.join(alias, receiver);
    let lookup = Cause::one(MemberAt("Item.Item.Key"), member[Member]);
    let need = requirement(
        db,
        &lookup,
        &[X],
        &[(binding, Member), (item, Member)],
        Some(3),
    );
    choose(
        db,
        &need,
        [
            (item, application(Dep::default(), decision)),
            (binding, integer),
        ],
    );
}
