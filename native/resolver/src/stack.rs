//! The sized resolution thread (plan R4).
//!
//! Resolution uses plain recursion. It runs on a dedicated thread whose stack has room
//! for the number of levels the caller may recurse. Each recursion path is bounded
//! before the stack can run out: template paths by a depth counter, import linking by
//! the number of files (a file is entered at most once on any chain), collection by the
//! parser's tree depth limit.

/// Stack reserved per level of recursion. Tests measure the real cost per level and
/// check that it stays far below this.
pub const STACK_BYTES_PER_LEVEL: usize = 16 * 1024;

/// Stack reserved beyond the counted levels.
pub const STACK_MARGIN: usize = 16 * 1024 * 1024;

/// The address of a local variable, for measuring stack use between two points.
#[inline(never)]
pub fn position() -> usize {
    let marker = 0u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// Run `work` on a thread with room for `levels` levels of recursion. A panic becomes
/// an `E_INTERNAL` error instead of escaping to the caller.
pub fn run<T: Send>(levels: usize, work: impl FnOnce() -> T + Send) -> Result<T, String> {
    let stack = levels.saturating_mul(STACK_BYTES_PER_LEVEL).saturating_add(STACK_MARGIN);
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("garns-resolver".into())
            .stack_size(stack)
            .spawn_scoped(scope, work)
            .map_err(|e| format!("cannot start the resolution thread: {e}"))?
            .join()
            .map_err(|_| "E_INTERNAL: resolver panicked".to_owned())
    })
}
