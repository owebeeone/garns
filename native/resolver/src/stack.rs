//! The sized resolution thread (plan R4).
//!
//! Resolution uses plain recursion. It runs on a dedicated thread whose stack has room
//! for the number of levels the caller may recurse. Each recursion path is bounded
//! before the stack can run out: template paths by a depth counter, import linking by
//! the number of files (a file is entered at most once on any chain), collection by the
//! parser's tree depth limit.
//!
//! Sizing rule (Gate 0, Safety P2-5): the reservation is at least the limit times the
//! worst-case stack per counted level, plus a margin. The worst case includes the
//! deepest source-shaped nesting between two counted entries, which the parser's tree
//! depth limit (`MAX_CST_DEPTH`) bounds: in the prototype, a chain whose alias body nests
//! `Box[...]` 28 deep, the most the parser accepts. With rustc 1.96.0 it measured, per
//! counted level, 26,911 B (release) and 89,038 B (debug) on macOS arm64, and 29,695 B
//! and 89,998 B on Windows x86_64. Tests and `examples/gate0.rs` drive that chain to the
//! default limit in both profiles.
//!
//! Platform assumption (Safety P3-5): a 64-bit address space with lazily committed thread
//! stacks, so a reservation costs address space, not memory. Where the thread cannot
//! start (an address-space limit below the reservation, strict overcommit, a 32-bit
//! target), `run` returns an `E_INTERNAL` error that names the reservation in bytes, the
//! limit and `--max-template-depth`, with no panic and no abort.

/// Stack reserved per counted level: about twice the largest worst case measured above,
/// rounded up, per build profile, since unoptimized frames are about three times larger.
pub const STACK_BYTES_PER_LEVEL: usize = if cfg!(debug_assertions) { 192 * 1024 } else { 64 * 1024 };

/// Stack reserved beyond the counted levels.
pub const STACK_MARGIN: usize = 16 * 1024 * 1024;

/// The address of a local variable, for measuring stack use between two points.
#[inline(never)]
pub fn position() -> usize {
    let marker = 0u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// The stack reserved for `levels` levels: `STACK_BYTES_PER_LEVEL` each, plus
/// `STACK_MARGIN`.
pub fn reservation(levels: usize) -> usize {
    levels.saturating_mul(STACK_BYTES_PER_LEVEL).saturating_add(STACK_MARGIN)
}

/// Run `work` on a thread with room for `levels` levels of recursion. A panic becomes
/// an `E_INTERNAL` error carrying the panic's payload instead of escaping to the caller.
/// If the thread cannot start, the `E_INTERNAL` error names the reservation, the limit
/// and the option that lowers it.
pub fn run<T: Send>(levels: usize, work: impl FnOnce() -> T + Send) -> Result<T, String> {
    let stack = reservation(levels);
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .name("garns-resolver".into())
            .stack_size(stack)
            .spawn_scoped(scope, work)
            .map_err(|error| {
                format!(
                    "E_INTERNAL: cannot start the resolution thread: reserving {stack} bytes of stack \
                     for a depth limit of {levels} levels failed ({error}); lower the limit with \
                     --max-template-depth"
                )
            })?;
        thread.join().map_err(internal)
    })
}

/// Run `work` on the caller's thread. A panic becomes the same `E_INTERNAL` error as on
/// the sized thread (`run`), carrying its payload, instead of unwinding into the caller.
/// For binding code that runs on Python's thread (Gate 0 Safety P2-6).
pub fn guard<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(internal)
}

/// `E_INTERNAL: <payload>` for a caught panic.
fn internal(payload: Box<dyn std::any::Any + Send>) -> String {
    let message = if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_owned()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "a panic whose payload is not text".to_owned()
    };
    format!("E_INTERNAL: {message}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_turns_a_panic_into_e_internal_with_its_payload() {
        assert_eq!(guard(|| 7), Ok(7));
        let formatted = guard(|| -> u8 { panic!("injected failure {}", 42) });
        assert_eq!(formatted, Err("E_INTERNAL: injected failure 42".to_owned()));
        let literal = guard(|| -> u8 { panic!("injected literal") });
        assert_eq!(literal, Err("E_INTERNAL: injected literal".to_owned()));
        let other = guard(|| -> u8 { std::panic::panic_any(5_u32) });
        assert_eq!(other, Err("E_INTERNAL: a panic whose payload is not text".to_owned()));
        // The sized thread converts its panics the same way.
        let threaded = run(8, || -> u8 { panic!("injected on the sized thread") });
        assert_eq!(threaded, Err("E_INTERNAL: injected on the sized thread".to_owned()));
    }

    #[test]
    fn spawn_failure_names_the_reservation_and_the_option() {
        // About 2^62 bytes: more than a 64-bit address space can reserve.
        let levels = usize::MAX / 4 / STACK_BYTES_PER_LEVEL;
        let error = run(levels, || ()).expect_err("an unreservable stack cannot start");
        assert!(error.starts_with("E_INTERNAL: cannot start the resolution thread"), "{error}");
        assert!(error.contains(&format!("reserving {} bytes", reservation(levels))), "{error}");
        assert!(error.contains(&format!("depth limit of {levels} levels")), "{error}");
        assert!(error.contains("--max-template-depth"), "{error}");
    }
}
