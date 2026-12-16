use serde_json::json;
use std::{
    ffi::{CStr, c_char, c_void},
    ptr,
};
use zeroize::Zeroizing;
type Handle = *mut c_void;
type Str = *const c_char;
type Result<T> = std::result::Result<T, String>;
#[cfg_attr(
    target_os = "linux",
    link(name = "libfido2.so.1", kind = "dylib", modifiers = "+verbatim")
)]
#[cfg_attr(not(target_os = "linux"), link(name = "fido2"))]
unsafe extern "C" {
    fn fido_init(flags: i32);
    fn fido_strerr(code: i32) -> Str;
    fn fido_dev_new() -> Handle;
    fn fido_dev_free(d: *mut Handle);
    fn fido_dev_open(d: Handle, p: Str) -> i32;
    fn fido_dev_close(d: Handle) -> i32;
    fn fido_dev_set_timeout(d: Handle, ms: i32) -> i32;
    fn fido_dev_has_pin(d: Handle) -> bool;
    fn fido_dev_set_pin(d: Handle, new: Str, old: Str) -> i32;
    fn fido_dev_set_pin_minlen(d: Handle, len: usize, pin: Str) -> i32;
    fn fido_credman_rp_new() -> Handle;
    fn fido_credman_rp_free(h: *mut Handle);
    fn fido_credman_get_dev_rp(d: Handle, h: Handle, pin: Str) -> i32;
    fn fido_credman_rp_count(h: Handle) -> usize;
    fn fido_credman_rp_id(h: Handle, i: usize) -> Str;
    fn fido_credman_rk_new() -> Handle;
    fn fido_credman_rk_free(h: *mut Handle);
    fn fido_credman_get_dev_rk(d: Handle, rp: Str, h: Handle, pin: Str) -> i32;
    fn fido_credman_rk_count(h: Handle) -> usize;
    fn fido_credman_rk(h: Handle, i: usize) -> Handle;
    fn fido_cred_user_name(c: Handle) -> Str;
    fn fido_cred_id_len(c: Handle) -> usize;
    fn fido_cred_id_ptr(c: Handle) -> *const u8;
    fn fido_credman_del_dev_rk(d: Handle, id: *const u8, len: usize, pin: Str) -> i32;
}
struct Owned(Handle, unsafe extern "C" fn(*mut Handle));
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { (self.1)(&mut self.0) }
    }
}
unsafe extern "C" fn close(p: *mut Handle) {
    unsafe {
        fido_dev_close(*p);
        fido_dev_free(p)
    }
}
fn checked(code: i32) -> Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(unsafe { label(fido_strerr(code)) })
    }
}
unsafe fn label(s: Str) -> String {
    if s.is_null() {
        return "—".into();
    }
    unsafe { CStr::from_ptr(s) }
        .to_string_lossy()
        .chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect()
}
fn manage(path: &str, action: &str) -> Result<String> {
    let path = std::ffi::CString::new(path).map_err(|_| "Invalid device")?;
    // Keep the same open device and credential owners throughout confirmation.
    unsafe {
        fido_init(0);
        let mut dev = Owned(fido_dev_new(), fido_dev_free);
        let d = dev.0;
        if d.is_null() {
            return Err("No device".into());
        }
        checked(fido_dev_set_timeout(d, 15000))?;
        checked(fido_dev_open(d, path.as_ptr()))?;
        dev.1 = close;
        let old = if fido_dev_has_pin(d) {
            Some(ask("Current PIN")?)
        } else {
            None
        };
        let pin = old.as_ref().map_or(ptr::null(), |p| p.as_ptr().cast());
        if action == "pin" {
            let new = ask("New PIN")?;
            if new != ask("Repeat new PIN")? {
                return Err("PINs differ".into());
            }
            checked(fido_dev_set_pin(d, new.as_ptr().cast(), pin))?;
            return Ok("PIN saved".into());
        }
        if pin.is_null() {
            return Err("Set a PIN first".into());
        }
        if action == "minimum" {
            let n = choose(
                &(4..=12).map(|i| i.to_string()).collect::<Vec<_>>(),
                "Minimum PIN length · cannot be lowered without reset",
            )? + 4;
            confirm(&format!(
                "Require at least {n} characters? This may force a PIN change."
            ))?;
            checked(fido_dev_set_pin_minlen(d, n, pin))?;
            return Ok("Policy saved".into());
        }
        let rp = Owned(fido_credman_rp_new(), fido_credman_rp_free);
        if rp.0.is_null() {
            return Err("Allocation failed".into());
        }
        checked(fido_credman_get_dev_rp(d, rp.0, pin))?;
        let sites: Vec<_> = (0..fido_credman_rp_count(rp.0))
            .map(|i| label(fido_credman_rp_id(rp.0, i)))
            .collect();
        if sites.is_empty() {
            return Ok("No discoverable credentials".into());
        }
        let site = choose(&sites, "Select a site")?;
        let rk = Owned(fido_credman_rk_new(), fido_credman_rk_free);
        let id = fido_credman_rp_id(rp.0, site);
        if rk.0.is_null() || id.is_null() {
            return Err("Missing site".into());
        }
        checked(fido_credman_get_dev_rk(d, id, rk.0, pin))?;
        let mut users = vec![];
        for i in 0..fido_credman_rk_count(rk.0) {
            let c = fido_credman_rk(rk.0, i);
            if c.is_null() {
                return Err("Invalid credential".into());
            }
            users.push(label(fido_cred_user_name(c)));
        }
        let i = choose(
            &users,
            "Accounts · choose one to review, or close to finish",
        )?;
        if users[i] == "—" || users.iter().filter(|u| **u == users[i]).count() != 1 {
            return Err("Ambiguous account · deletion disabled".into());
        }
        confirm(&format!(
            "Delete this passkey permanently?\n{}\n{}\nYou may lose access. Verify another sign-in method first.",
            sites[site], users[i]
        ))?;
        let c = fido_credman_rk(rk.0, i);
        checked(fido_credman_del_dev_rk(
            d,
            fido_cred_id_ptr(c),
            fido_cred_id_len(c),
            pin,
        ))?;
        Ok("Passkey removed".into())
    }
}
use std::sync::{Mutex, mpsc};
use std::time::Duration;
type Answer = Option<Zeroizing<String>>;
static PROMPT: Mutex<Option<(String, mpsc::Sender<Answer>)>> = Mutex::new(None);
pub fn prompt() -> String {
    PROMPT
        .lock()
        .unwrap()
        .as_ref()
        .map(|x| x.0.clone())
        .unwrap_or_default()
}
pub fn respond(answer: Option<String>) {
    if let Some((_, tx)) = PROMPT.lock().unwrap().take() {
        let _ = tx.send(answer.map(Zeroizing::new));
    }
}
fn request(kind: &str, title: &str, items: &[String]) -> Result<Zeroizing<String>> {
    let (tx, rx) = mpsc::channel();
    *PROMPT.lock().unwrap() = Some((
        json!({"kind":kind,"title":title,"items":items}).to_string(),
        tx,
    ));
    let result = rx.recv_timeout(Duration::from_secs(90));
    PROMPT.lock().unwrap().take();
    result.ok().flatten().ok_or("Cancelled or expired".into())
}
fn confirm(title: &str) -> Result<()> {
    if request("confirm", title, &[])?.as_str() == "yes" {
        Ok(())
    } else {
        Err("Cancelled".into())
    }
}
fn ask(title: &str) -> Result<Zeroizing<String>> {
    let mut v = request("pin", title, &[])?;
    if v.is_empty() || v.len() > 63 || v.contains('\0') {
        return Err("Invalid PIN length".into());
    }
    v.push('\0');
    Ok(v)
}
fn choose(items: &[String], title: &str) -> Result<usize> {
    if items.is_empty() {
        return Err("Nothing to show".into());
    }
    request("choose", title, items)?
        .parse::<usize>()
        .ok()
        .filter(|&i| i < items.len())
        .ok_or("Invalid selection".into())
}
#[cfg_attr(
    target_os = "linux",
    link(name = "libfido2.so.1", kind = "dylib", modifiers = "+verbatim")
)]
#[cfg_attr(not(target_os = "linux"), link(name = "fido2"))]
unsafe extern "C" {
    fn fido_dev_info_new(n: usize) -> Handle;
    fn fido_dev_info_manifest(h: Handle, n: usize, count: *mut usize) -> i32;
    fn fido_dev_info_free(h: *mut Handle, n: usize);
    fn fido_dev_info_ptr(h: Handle, i: usize) -> Handle;
    fn fido_dev_info_path(h: Handle) -> Str;
    fn fido_dev_info_manufacturer_string(h: Handle) -> Str;
    fn fido_dev_info_product_string(h: Handle) -> Str;
    fn fido_dev_info_vendor(h: Handle) -> i16;
    fn fido_dev_info_product(h: Handle) -> i16;
    fn fido_dev_get_retry_count(d: Handle, count: *mut i32) -> i32;
    fn fido_cbor_info_new() -> Handle;
    fn fido_cbor_info_free(h: *mut Handle);
    fn fido_dev_get_cbor_info(d: Handle, h: Handle) -> i32;
    fn fido_cbor_info_rk_remaining(h: Handle) -> i64;
    fn fido_cbor_info_minpinlen(h: Handle) -> u64;
    fn fido_cbor_info_options_len(h: Handle) -> usize;
    fn fido_cbor_info_options_name_ptr(h: Handle) -> *const Str;
    fn fido_cbor_info_options_value_ptr(h: Handle) -> *const bool;
    fn fido_cbor_info_versions_len(h: Handle) -> usize;
    fn fido_cbor_info_versions_ptr(h: Handle) -> *const Str;
}
unsafe extern "C" fn free_list(h: *mut Handle) {
    unsafe { fido_dev_info_free(h, 32) }
}
fn scan() -> Result<Vec<serde_json::Value>> {
    unsafe {
        fido_init(0);
        let list = Owned(fido_dev_info_new(32), free_list);
        if list.0.is_null() {
            return Err("Allocation failed".into());
        }
        let mut count = 0;
        checked(fido_dev_info_manifest(list.0, 32, &mut count))?;
        let mut keys = vec![];
        for i in 0..count {
            let item = fido_dev_info_ptr(list.0, i);
            if item.is_null() {
                continue;
            }
            let p = fido_dev_info_path(item);
            if p.is_null() {
                continue;
            }
            let path = CStr::from_ptr(p).to_string_lossy();
            let name = format!(
                "{} {}",
                label(fido_dev_info_manufacturer_string(item)),
                label(fido_dev_info_product_string(item))
            );
            let usb = format!(
                "{:04x}:{:04x}",
                fido_dev_info_vendor(item) as u16,
                fido_dev_info_product(item) as u16
            );
            let mut key = json!({"name":name,"path":path,"usb":usb,"versions":"Unavailable · check permissions","options":[]});
            let mut dev = Owned(fido_dev_new(), fido_dev_free);
            let d = dev.0;
            if !d.is_null() && fido_dev_set_timeout(d, 3000) == 0 && fido_dev_open(d, p) == 0 {
                dev.1 = close;
                let info = Owned(fido_cbor_info_new(), fido_cbor_info_free);
                let h = info.0;
                if !h.is_null() && fido_dev_get_cbor_info(d, h) == 0 {
                    let versions: Vec<_> = (0..fido_cbor_info_versions_len(h))
                        .map(|i| label(*fido_cbor_info_versions_ptr(h).add(i)))
                        .collect();
                    let mut options = vec![];
                    for j in 0..fido_cbor_info_options_len(h) {
                        let name = label(*fido_cbor_info_options_name_ptr(h).add(j));
                        if name == "clientPin" || *fido_cbor_info_options_value_ptr(h).add(j) {
                            options.push(name)
                        }
                    }
                    let mut retries = -1;
                    if fido_dev_has_pin(d) {
                        fido_dev_get_retry_count(d, &mut retries);
                    }
                    key = json!({"path":path,"name":name,"usb":usb,"versions":versions.join("   /   "),"options":options,"remaining":fido_cbor_info_rk_remaining(h),"min":fido_cbor_info_minpinlen(h),"pin":fido_dev_has_pin(d),"retries":retries});
                }
            }
            keys.push(key);
        }
        Ok(keys)
    }
}
pub fn run(action: &str, path: &str) -> String {
    let result = scan().and_then(|keys| {
        if action == "scan" {
            return Ok((keys, String::new()));
        }
        let key = keys
            .iter()
            .find(|k| k["path"] == path)
            .ok_or("Key disconnected")?;
        let cap = match action {
            "pin" => "clientPin",
            "minimum" => "setMinPINLength",
            "accounts" => "credMgmt",
            _ => return Err("Unknown action".into()),
        };
        if !key["options"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == cap))
        {
            return Err("Unsupported".into());
        }
        let message = manage(path, action).unwrap_or_else(|s| s);
        Ok((scan()?, message))
    });
    let (keys, message) = result.unwrap_or_else(|s| (vec![], s));
    json!({"keys":keys,"message":message}).to_string()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_read_only() {
        let s = run("scan", "");
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["message"], "");
        assert!(v["keys"].is_array());
    }
    #[test]
    fn invalid_target() {
        assert!(run("pin", "invalid").contains("disconnected"))
    }
    #[test]
    fn prompt_boundaries() {
        fn reply<T: Send + 'static>(
            input: Option<&str>,
            operation: impl FnOnce() -> Result<T> + Send + 'static,
        ) -> Result<T> {
            let worker = std::thread::spawn(operation);
            for _ in 0..500 {
                if !prompt().is_empty() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(!prompt().is_empty());
            respond(input.map(str::to_string));
            let value = worker.join().unwrap();
            assert!(prompt().is_empty());
            value
        }
        assert!(reply(None, || confirm("Confirm")).is_err());
        assert!(reply(Some("no"), || confirm("Confirm")).is_err());
        assert!(reply(Some("yes"), || confirm("Confirm")).is_ok());
        assert!(reply(Some("1"), || choose(&["only".into()], "Choose")).is_err());
        assert!(reply(Some(""), || ask("Mock")).is_err());
        assert!(reply(Some("a\0b"), || ask("Mock")).is_err());
    }
}
