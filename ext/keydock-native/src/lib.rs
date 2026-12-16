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
/// Serialized hardware operations and short-lived prompts.
pub struct Dock;
#[module]
impl Dock {
    /// Current prompt as JSON, or an empty string.
    pub fn question() -> String {
        device::prompt()
    }
    /// Answer the active prompt once.
    pub fn answer(value: String) {
        device::respond(Some(value))
    }
    /// Dismiss the active prompt without submitting input.
    pub fn cancel() {
        device::respond(None)
    }
    /// Last device snapshot as JSON.
    pub fn read() -> String {
        STATE.lock().unwrap().clone()
    }
    /// Start a worker if no operation is pending.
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
    /// Whether a worker owns the device session.
    pub fn busy() -> bool {
        BUSY.load(Ordering::SeqCst)
    }
}
