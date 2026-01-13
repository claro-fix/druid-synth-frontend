pub trait Clock: 'static {
    fn now_ms(&self) -> u64;
    fn timeout(&self, ms: u32, f: impl FnOnce() + 'static);
}

pub struct RealClock;
impl Clock for RealClock {
    fn now_ms(&self) -> u64 {
        js_sys::Date::now() as u64
    }
    fn timeout(&self, ms: u32, f: impl FnOnce() + 'static) {
        // gloo timeouts cancel on drop; forget the handle so the callback actually fires.
        gloo::timers::callback::Timeout::new(ms, f).forget();
    }
}
