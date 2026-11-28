/// A test that `#[framed]` accepts `async unsafe fn`, with the body still being
/// an unsafe context, and that the frames show up in the task dump.
mod util;
use async_backtrace::framed;

struct Counter {
    hits: u32,
}

impl Counter {
    #[framed]
    async unsafe fn bump(this: *mut Counter) -> u32 {
        // Dereferencing a raw pointer needs the body of an `unsafe fn` to be an
        // unsafe context, which must survive the rewrite done by the macro.
        (*this).hits += 1;
        (*this).hits
    }

    #[framed]
    pub(crate) async unsafe fn dump(&self) -> String {
        util::strip(async_backtrace::taskdump_tree(true))
    }
}

#[framed]
async unsafe fn free_fn(value: *const u32) -> u32 {
    *value + 1
}

#[framed]
async unsafe fn generic<T: Copy + Send>(value: *const T) -> T {
    *value
}

// One test only: the task dump is process-wide, so a second test running on
// another thread would show up in it.
#[test]
fn unsafe_async_fn() {
    util::model(|| {
        let mut counter = Counter { hits: 0 };
        let ptr: *mut Counter = &mut counter;

        assert_eq!(util::run(unsafe { Counter::bump(ptr) }), 1);
        assert_eq!(util::run(unsafe { Counter::bump(ptr) }), 2);

        let seven = 7u32;
        assert_eq!(util::run(unsafe { free_fn(&seven) }), 8);
        assert_eq!(util::run(unsafe { generic(&seven) }), 7);

        let dump = util::run(unsafe { counter.dump() });
        pretty_assertions::assert_str_eq!(
            dump,
            "\
╼ unsafe_async_fn::Counter::dump::{{closure}} at backtrace/tests/unsafe-async-fn.rs:LINE:COL"
        );
    });
}
