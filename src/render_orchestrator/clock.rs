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
        let _ = gloo::timers::callback::Timeout::new(ms, f);
    }
}
