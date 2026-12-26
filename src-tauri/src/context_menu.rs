//! Linux: anchor context menus at the pointer inside our own window (Wayland/X11)
//! and watch in-flight menus so a menu GTK hides without reporting "cancel" or
//! "selection-done" cannot wedge Tauri's event loop forever.
//!
//! Without a position, muda anchors the menu to the X11 root window. Wayland has no
//! root window, so GTK cannot parent the popup and places it at the center/wrong spot.
//! Reading the pointer position relative to our own GDK window fixes positioning on
//! both Wayland and X11.
//!
//! Ported from YashaNoos/Hoshi-Reader-for-Linux-unofficial- (0007 & 0022, GPL-3.0).

#[cfg(target_os = "linux")]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    use gtk::glib;
    use gtk::prelude::*;
    use tauri::menu::{ContextMenu, Menu};
    use tauri::{LogicalPosition, Manager, ResourceId, Runtime, Webview, Window};

    static POPUPS_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
    static WATCHER_RUNNING: AtomicBool = AtomicBool::new(false);

    struct InFlight;

    impl InFlight {
        fn start() -> Self {
            POPUPS_IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
            InFlight
        }
    }

    impl Drop for InFlight {
        fn drop(&mut self) {
            let _ = POPUPS_IN_FLIGHT.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                Some(n.saturating_sub(1))
            });
        }
    }

    fn pointer_position<R: Runtime>(window: &Window<R>) -> Option<(i32, i32)> {
        let gdk_window = window.gtk_window().ok()?.window()?;
        let pointer = gdk_window.display().default_seat()?.pointer()?;
        let (_, x, y, _) = gdk_window.device_position(&pointer);
        Some((x, y))
    }

    /// Main thread. muda's nested loop runs gtk_main_iteration(), which dispatches
    /// GLib timeouts like this one, so the check runs even while that loop is stuck.
    fn cancel_menus_that_failed_to_show() {
        if WATCHER_RUNNING.swap(true, Ordering::SeqCst) {
            return;
        }
        glib::timeout_add_local(Duration::from_millis(100), || {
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

    pub async fn popup<R: Runtime>(
        webview: Webview<R>,
        window: Window<R>,
        rid: ResourceId,
    ) -> Result<(), String> {
        let menu = webview
            .resources_table()
            .get::<Menu<R>>(rid)
            .map_err(|error| error.to_string())?;
        let _in_flight = InFlight::start();
        let (sender, receiver) = mpsc::channel();
        let target = window.clone();
        window
            .run_on_main_thread(move || {
                sender.send(pointer_position(&target)).ok();
                cancel_menus_that_failed_to_show();
            })
            .map_err(|error| error.to_string())?;
        let position = receiver.recv().ok().flatten();
        match position {
            Some((x, y)) => menu.popup_at(window, LogicalPosition::new(x as f64, y as f64)),
            None => menu.popup(window),
        }
        .map_err(|error| error.to_string())
    }
}

#[tauri::command]
pub async fn popup_menu_at_pointer<R: tauri::Runtime>(
    _webview: tauri::Webview<R>,
    _window: tauri::Window<R>,
    _rid: tauri::ResourceId,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return imp::popup(_webview, _window, _rid).await;
    #[cfg(not(target_os = "linux"))]
    Ok(())
}
