/// A test that async-backtrace is well-behaved when a frame is dropped from
/// one thread while a sibling frame is concurrently registered from another.
///
/// This reproduces the scenario found via ThreadSanitizer: `sibling_a` is
/// polled once (registering itself as a child of `outer`), then moved to
/// another thread and dropped there -- unregistering itself from
/// `outer`'s children. Meanwhile, `outer` continues executing on its own
/// thread and registers `sibling_b` as a new child of the very same list,
/// concurrently with the drop above.
mod util;
use async_backtrace::framed;
use futures::future::FutureExt;

#[test]
fn cross_thread_drop() {
    util::model(|| util::run(outer()));
}

#[framed]
async fn outer() {
    let mut sibling_a = Box::pin(sibling_a());

    // Poll once so `sibling_a` registers itself as a child of `outer`, then
    // never poll it again.
    let _ = sibling_a.as_mut().now_or_never();

    // Drop `sibling_a` on another thread. This unregisters it from
    // `outer`'s children, unsynchronized with whatever `outer` does next.
    let handle = util::thread::spawn(move || drop(sibling_a));

    // Meanwhile, register a second child into the SAME list, on THIS
    // thread, concurrently with the drop above.
    sibling_b().await;

    handle.join().unwrap();
}

#[framed]
async fn sibling_a() {
    tokio::task::yield_now().await;
}

#[framed]
async fn sibling_b() {}
