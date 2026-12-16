use nsh_core::prelude::*;
mod device;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
static BUSY: AtomicBool = AtomicBool::new(false);
static STATE: Mutex<String> = Mutex::new(String::new());
#[native_module("keydock-native")]
fn native(registry: &mut Registry) {
    registry.module::<Dock>();
}
#[module]
pub struct Dock;
#[module]
impl Dock {
    pub fn question() -> String {
        device::prompt()
    }
    pub fn answer(value: String) {
        device::respond(Some(value))
    }
    pub fn cancel() {
        device::respond(None)
    }
    pub fn read() -> String {
        STATE.lock().unwrap().clone()
    }
    pub fn start(action: String, path: String) -> bool {
        if BUSY.swap(true, Ordering::SeqCst) {
            return false;
        }
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(|| device::run(&action, &path))
                .unwrap_or_else(|_| r#"{"keys":[],"message":"Device worker failed"}"#.into());
            *STATE.lock().unwrap() = result;
            BUSY.store(false, Ordering::SeqCst);
        });
        true
    }
    pub fn busy() -> bool {
        BUSY.load(Ordering::SeqCst)
    }
}
