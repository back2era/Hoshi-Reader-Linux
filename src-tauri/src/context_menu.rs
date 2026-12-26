//! Linux: watch in-flight context menus so a menu GTK hides without reporting
//! "cancel" or "selection-done" cannot wedge Tauri's event loop forever.
//!
//! muda shows the menu from inside Tauri's event loop and runs a nested GTK loop
//! until the menu sends "cancel" or "selection-done". On Wayland (compositor closes
//! popup, e.g. clicking the title bar) or X11 (another client holds a grab), GTK can
//! hide the menu silently, blocking the event loop so close buttons and Alt+F4 stop
//! responding. While a popup is in flight, periodically check if any gtk::Menu is
//! visible and call `menu.cancel()` when none is.
//!
//! Ported from YashaNoos/Hoshi-Reader-for-Linux-unofficial- (0022, GPL-3.0).

#[cfg(target_os = "linux")]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    use gtk::glib;
    use gtk::prelude::*;
    use tauri::{Runtime, WebviewWindow};

    static POPUPS_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
    static WATCHER_RUNNING: AtomicBool = AtomicBool::new(false);

    /// Main thread. muda's nested loop runs gtk_main_iteration(), which dispatches
    /// GLib timeouts like this one, so the check runs even while that loop is stuck.
    fn start_watcher() {
        if WATCHER_RUNNING.swap(true, Ordering::SeqCst) {
            return;
        }
        glib::timeout_add_local(Duration::from_millis(150), || {
            if POPUPS_IN_FLIGHT.load(Ordering::SeqCst) == 0 {
                WATCHER_RUNNING.store(false, Ordering::SeqCst);
                return glib::ControlFlow::Break;
            }
            let menus: Vec<gtk::Menu> = gtk::Window::list_toplevels()
                .into_iter()
                .filter_map(|toplevel| {
                    toplevel
                        .downcast::<gtk::Window>()
                        .ok()?
                        .child()?
                        .downcast()
                        .ok()
                })
                .collect();
            // Before muda has shown the menu, or after it is closed, nothing listens
            // to "cancel"; emitting it then does nothing.
            if !menus.iter().any(|menu| menu.get_visible()) {
                for menu in &menus {
                    menu.cancel();
                }
            }
            glib::ControlFlow::Continue
        });
    }

    pub fn begin<R: Runtime>(window: &WebviewWindow<R>) {
        POPUPS_IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
        let _ = window.run_on_main_thread(start_watcher);
    }

    pub fn end() {
        let _ = POPUPS_IN_FLIGHT.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
            Some(n.saturating_sub(1))
        });
    }
}

#[tauri::command]
pub fn begin_context_menu<R: tauri::Runtime>(_window: tauri::WebviewWindow<R>) {
    #[cfg(target_os = "linux")]
    imp::begin(&_window);
}

#[tauri::command]
pub fn end_context_menu() {
    #[cfg(target_os = "linux")]
    imp::end();
}
