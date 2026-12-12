/// Cycles describe a graph cause, not a unique failing leaf. Members are an
/// unordered set of semantic keys; their storage order must not select a public
/// diagnostic or failure policy.
#[derive(Clone, Debug)]
enum StallCause<K> {
    Cycle(Rc<[K]>),
    SchedulerInvariant,
}

/// A selective retirement policy declined a required cut. Completed work stays
/// available, and the caller may resume the run with a different policy.
#[derive(Clone, Debug)]
enum UnretiredStall<K> {
    Cycle(Rc<[K]>),
    SchedulerInvariant(K),
}

// Exercise the low-level driver with the original unit labels and control
// over partial progress. Session clients cannot bypass policy and depth.
struct Unit;
impl<K, V> Policy<K, V, ()> for Unit {
    fn cost(&self, _: &K, _: &K) -> u32 {
        0
    }
    fn limit(&self, _: &K, _: Option<&()>) -> V {
        panic!("fixture is unbounded")
    }
    fn has_limit(&self, _: &V) -> bool {
        false
    }
    fn cycle(&self, _: &Component<K, ()>) -> Result<Cut<V>, Abort> {
        panic!("fixture supplies its own cycle handler")
    }
}

impl<'r, K: Copy + Eq + Hash + 'r, V: 'r> TaskContext<'r, K, V> {
    fn request(&self, key: K) -> Dependency<'r, K, V, ()> {
        self.get(key, ())
    }
    fn request_all(&self, keys: impl IntoIterator<Item = K>) -> JoinFuture<'r, K, V, ()> {
        self.all(keys.into_iter().map(|key| (key, ())))
    }
}

impl<K> From<Abort> for UnretiredStall<K> {
    fn from(error: Abort) -> Self {
        panic!("unexpected scheduler abort {error:?}")
    }
}

impl<'r, K: Copy + Eq + Hash + 'r, V: 'r> Run<'r, K, V> {
    fn new(factory: impl Fn(TaskContext<'r, K, V>, K) -> LocalFuture<'r, V> + 'r) -> Self {
        Self::start(
            Rc::new(map()),
            Metrics::default(),
            usize::MAX,
            &Unit,
            move |cx, key| {
                let value = factory(cx, key);
                Box::pin(async move { Ok(value.await) })
            },
        )
    }
    fn run_closed(&mut self, mut terminal: impl FnMut(&K, StallCause<K>) -> V) {
        assert!(
            self.run_closed_selective(|key, cause| Some(terminal(key, cause)))
                .is_ok()
        );
    }
    fn run_closed_selective(
        &mut self,
        terminal: impl FnMut(&K, StallCause<K>) -> Option<V>,
    ) -> Result<(), UnretiredStall<K>> {
        let terminal = RefCell::new(terminal);
        self.finish(
            |component| {
                let keys = &component.members;
                let outcomes: Vec<_> = keys
                    .iter()
                    .map(|key| terminal.borrow_mut()(key, StallCause::Cycle(keys.clone())))
                    .collect();
                if outcomes.iter().all(Option::is_none) {
                    return Err(UnretiredStall::Cycle(keys.clone()));
                }
                Ok(Cut::Projected {
                    contains_concept: false,
                    outcomes,
                })
            },
            |key| {
                terminal.borrow_mut()(key, StallCause::SchedulerInvariant)
                    .ok_or(UnretiredStall::SchedulerInvariant(*key))
            },
        )
    }
}
