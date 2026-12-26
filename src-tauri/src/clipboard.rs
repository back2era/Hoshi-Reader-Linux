fn read(since: Option<i64>) -> (i64, Option<String>) {
    let count = change_count();
    let text = if since.is_some_and(|since| since != count) {
        text()
    } else {
        None
    };
    (count, text)
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
pub fn clipboard_text(since: Option<i64>) -> (i64, Option<String>) {
    read(since)
}

// Linux: reading the clipboard asks its owner to send the data. When the owner is
// this app (text copied inside Hoshi, e.g. from a definition), GTK's main thread has
// to answer that request, so the read must not run on the main thread, where
// synchronous commands run: the app can freeze. Read on a blocking worker instead;
// a read that does not finish in time only pauses the clipboard monitor.
// Ported from YashaNoos/Hoshi-Reader-for-Linux-unofficial- (0010, GPL-3.0).
#[cfg(target_os = "linux")]
#[tauri::command]
pub async fn clipboard_text(since: Option<i64>) -> (i64, Option<String>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    static READING: AtomicBool = AtomicBool::new(false);
    let unchanged = || (since.unwrap_or_else(|| LAST_COUNT.load(Ordering::Relaxed)), None);
    if READING.swap(true, Ordering::AcqRel) {
        return unchanged();
    }
    let task = tauri::async_runtime::spawn_blocking(move || {
        let result = read(since);
        READING.store(false, Ordering::Release);
        result
    });
    match tokio::time::timeout(Duration::from_secs(2), task).await {
        Ok(Ok(result)) => result,
        _ => unchanged(),
    }
}

#[cfg(target_os = "macos")]
fn pasteboard() -> *mut objc2::runtime::AnyObject {
    use objc2::runtime::AnyClass;
    unsafe { objc2::msg_send![AnyClass::get(c"NSPasteboard").unwrap(), generalPasteboard] }
}

#[cfg(target_os = "macos")]
fn change_count() -> i64 {
    let count: isize = unsafe { objc2::msg_send![pasteboard(), changeCount] };
    count as i64
}

#[cfg(target_os = "macos")]
fn string_for_type(kind: &std::ffi::CStr) -> Option<String> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use std::ffi::{CStr, c_char};
    unsafe {
        let kind: *mut AnyObject = msg_send![
            AnyClass::get(c"NSString").unwrap(),
            stringWithUTF8String: kind.as_ptr()
        ];
        let string: *mut AnyObject = msg_send![pasteboard(), stringForType: kind];
        if string.is_null() {
            return None;
        }
        let utf8: *const c_char = msg_send![string, UTF8String];
        Some(CStr::from_ptr(utf8).to_string_lossy().into_owned())
    }
}

#[cfg(target_os = "macos")]
fn text() -> Option<String> {
    if string_for_type(c"public.file-url").is_some() {
        return None;
    }
    string_for_type(c"public.utf8-plain-text")
}

#[cfg(windows)]
fn change_count() -> i64 {
    unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() as i64 }
}

#[cfg(windows)]
fn text() -> Option<String> {
    use std::ptr::null_mut;
    use std::time::Duration;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};

    const CF_UNICODETEXT: u32 = 13;

    unsafe {
        let opened = (0..5).any(|_| {
            OpenClipboard(null_mut()) != 0 || {
                std::thread::sleep(Duration::from_millis(10));
                false
            }
        });
        if !opened {
            return None;
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        let chars = GlobalLock(handle) as *const u16;
        let text = (!chars.is_null()).then(|| {
            let len = (0..).take_while(|&i| *chars.add(i) != 0).count();
            String::from_utf16_lossy(std::slice::from_raw_parts(chars, len))
        });
        GlobalUnlock(handle);
        CloseClipboard();
        text
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
fn run_paste(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

#[cfg(not(any(target_os = "macos", windows)))]
fn text() -> Option<String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        if let Some(types) = run_paste("wl-paste", &["--list-types"]) {
            if types.lines().any(|t| t.trim() == "text/uri-list") {
                return None;
            }
            return run_paste("wl-paste", &["--no-newline", "--type", "text/plain;charset=utf-8"])
                .or_else(|| run_paste("wl-paste", &["--no-newline", "--type", "text/plain"]));
        }
    }
    if let Some(types) = run_paste("xclip", &["-o", "-selection", "clipboard", "-t", "TARGETS"]) {
        if types.lines().any(|t| t.trim() == "text/uri-list") {
            return None;
        }
        return run_paste("xclip", &["-o", "-selection", "clipboard", "-t", "UTF8_STRING"])
            .or_else(|| run_paste("xclip", &["-o", "-selection", "clipboard"]));
    }
    run_paste("xsel", &["-ob"])
}

#[cfg(target_os = "linux")]
static LAST_COUNT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

#[cfg(not(any(target_os = "macos", windows)))]
fn change_count() -> i64 {
    let Some(content) = text() else {
        return 0;
    };
    let count = text_count(&content);
    #[cfg(target_os = "linux")]
    LAST_COUNT.store(count, std::sync::atomic::Ordering::Relaxed);
    count
}

// 53 bits: the count goes to JavaScript and comes back as `since`, and JavaScript
// numbers hold whole numbers exactly only up to 2^53. A 63-bit hash came back
// rounded, never matched, and every poll looked like a new copy: the copied text
// then replaced whatever the user had typed into the search box.
// Ported from YashaNoos/Hoshi-Reader-for-Linux-unofficial- (0024, GPL-3.0).
#[cfg(not(any(target_os = "macos", windows)))]
fn text_count(text: &str) -> i64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    (hasher.finish() >> 11) as i64
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn counts_survive_a_round_trip_through_javascript() {
        for text in ["食べる", "飲む", "読む", "結婚の守護女神", "a", " "] {
            let count = super::text_count(text);
            // A JavaScript number is an f64.
            assert_eq!(count as f64 as i64, count, "{text:?}");
            assert!((0..1 << 53).contains(&count), "{text:?}");
        }
    }
}
