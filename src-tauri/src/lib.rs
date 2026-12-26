pub type Fallible<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

mod aligner;
mod anki;
mod backup;
mod book;
mod clipboard;
#[cfg(target_os = "linux")]
mod close_watchdog;
mod context_menu;
mod crash;
mod css;
mod dict;
mod discord;
mod fonts;
mod hachidori;
mod highlights;
mod ime;
mod library;
mod local_audio;
#[cfg(windows)]
mod media_controls;
#[cfg(target_os = "linux")]
mod media_server;
mod menu_theme;
mod notes;
mod pcm;
mod sasayaki;
mod search;
mod statistics;
mod sync;
mod transcriber;
#[cfg(all(target_os = "linux", feature = "transcription"))]
mod transcription;
mod ttu_statistics;
mod updater;
mod wheel;
#[cfg(target_os = "macos")]
mod writing_tools;

use book::OpenBook;
use dict::LookupState;

static EXITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Default)]
struct PendingOpenFiles(std::sync::Mutex<Vec<String>>);

fn collect_epub_paths<I, S>(args: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    args.into_iter()
        .filter_map(|arg| {
            let path = std::path::Path::new(arg.as_ref());
            if path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
            {
                let resolved = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
                Some(resolved.to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect()
}

fn queue_open_files(app: &tauri::AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    use tauri::{Emitter, Manager};
    {
        let state = app.state::<PendingOpenFiles>();
        if let Ok(mut pending) = state.0.lock() {
            for path in paths {
                if !pending.contains(&path) {
                    pending.push(path);
                }
            }
        }
    }
    let _ = app.emit("hoshi://open-files", ());
}

fn focus_main_window(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn take_pending_open_files(state: tauri::State<'_, PendingOpenFiles>) -> Vec<String> {
    state
        .0
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default()
}

#[cfg(target_os = "linux")]
#[derive(serde::Deserialize)]
struct SavedWindowState {
    width: u32,
    height: u32,
    #[serde(default)]
    x: i32,
    #[serde(default)]
    y: i32,
    #[serde(default)]
    prev_x: i32,
    #[serde(default)]
    prev_y: i32,
    #[serde(default)]
    maximized: bool,
    #[serde(default)]
    fullscreen: bool,
}

#[cfg(target_os = "linux")]
fn is_wayland_session() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
        || std::env::var("XDG_SESSION_TYPE")
            .is_ok_and(|v| v.eq_ignore_ascii_case("wayland"))
}

#[cfg(target_os = "linux")]
fn load_saved_main_window_state(app: &tauri::AppHandle) -> Option<SavedWindowState> {
    use tauri::Manager;
    let path = app.path().app_config_dir().ok()?.join(".window-state.json");
    let data = std::fs::read_to_string(path).ok()?;
    let states: std::collections::HashMap<String, SavedWindowState> =
        serde_json::from_str(&data).ok()?;
    states
        .into_iter()
        .find(|(label, _)| label == "main")
        .map(|(_, s)| s)
        .filter(|s| s.width > 0 && s.height > 0)
}

#[cfg(target_os = "linux")]
fn apply_saved_window_config(app: &tauri::AppHandle, config: &mut tauri::utils::config::WindowConfig) {
    let Some(saved) = load_saved_main_window_state(app) else {
        return;
    };
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .filter(|s| *s > 0.0)
        .unwrap_or(1.0);
    let min_w = config.min_width.unwrap_or(0.0);
    let min_h = config.min_height.unwrap_or(0.0);
    let mut width = (saved.width as f64 / scale).round().max(min_w);
    let mut height = (saved.height as f64 / scale).round().max(min_h);
    if let Ok(Some(monitor)) = app.primary_monitor() {
        let msize = monitor.size().to_logical::<f64>(scale);
        if msize.width > 0.0 && msize.height > 0.0 {
            width = width.min(msize.width);
            height = height.min(msize.height);
        }
    }
    config.width = width;
    config.height = height;
    config.maximized = saved.maximized;
    config.fullscreen = saved.fullscreen;
    if !is_wayland_session() {
        let px = if saved.maximized { saved.prev_x } else { saved.x };
        let py = if saved.maximized { saved.prev_y } else { saved.y };
        config.x = Some(px as f64 / scale);
        config.y = Some(py as f64 / scale);
    }
}

pub fn run() {
    #[cfg(target_os = "macos")]
    writing_tools::disable();
    #[cfg(target_os = "macos")]
    wheel::mac::install();

    tauri::Builder::default()
        .manage(PendingOpenFiles::default())
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            focus_main_window(app);
            let paths = collect_epub_paths(argv.into_iter().skip(1));
            queue_open_files(app, paths);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin({
            let mut flags = tauri_plugin_window_state::StateFlags::all()
                & !tauri_plugin_window_state::StateFlags::VISIBLE;
            #[cfg(target_os = "linux")]
            if is_wayland_session() {
                flags &= !tauri_plugin_window_state::StateFlags::POSITION;
            }
            let builder = tauri_plugin_window_state::Builder::default().with_state_flags(flags);
            #[cfg(target_os = "linux")]
            let builder = builder.skip_initial_state("main");
            builder.build()
        })
        .manage(OpenBook::default())
        .manage(LookupState::default())
        .manage(anki::AnkiState::default())
        .register_asynchronous_uri_scheme_protocol("book", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(book::book_protocol(&app, request));
            });
        })
        .register_asynchronous_uri_scheme_protocol("cover", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(library::cover_protocol(&app, request));
            });
        })
        .register_asynchronous_uri_scheme_protocol("audiobook", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(sasayaki::audiobook_protocol(&app, request));
            });
        })
        .register_asynchronous_uri_scheme_protocol("image", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(dict::image_protocol(&app, request));
            });
        })
        .register_asynchronous_uri_scheme_protocol("audio", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            let uri = request.uri().to_string();
            tauri::async_runtime::spawn(async move {
                let (status, content_type, body) =
                    if let Some((source, file)) = local_audio::file_params(&uri) {
                        match local_audio::audio_bytes(&app, &source, &file) {
                            Some(body) => (200, local_audio::audio_format(&body).1, body),
                            None => (404, "text/plain", Vec::new()),
                        }
                    } else {
                        match anki::fetch_audio_source_list(&app, &uri).await {
                            Ok(body) => (200, "application/json", body),
                            Err(_) => (502, "application/json", Vec::new()),
                        }
                    };
                let response = tauri::http::Response::builder()
                    .status(status)
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Content-Type", content_type)
                    .body(body)
                    .unwrap();
                responder.respond(response);
            });
        })
        .invoke_handler(tauri::generate_handler![
            menu_theme::set_menu_theme,
            book::open_book,
            book::load_contents,
            book::save_book_image,
            take_pending_open_files,
            library::import_book,
            library::import_or_open_book,
            library::list_books,
            library::delete_book,
            library::rename_book,
            library::epub_author,
            library::set_book_author,
            library::set_book_series,
            library::load_series,
            library::save_series,
            library::load_book_info,
            search::search_book,
            highlights::load_highlights,
            highlights::save_highlights,
            notes::load_book_notes,
            notes::save_book_notes,
            ime::set_japanese_ime,
            wheel::set_sideways_wheel,
            clipboard::clipboard_text,
            context_menu::popup_menu_at_pointer,
            library::load_bookmark,
            library::load_pages,
            library::save_pages,
            library::load_bookmark_image,
            library::set_bookmark_image,
            library::clear_bookmark_image,
            library::mark_book_read,
            library::set_book_completed,
            library::book_epub_size,
            library::remove_book_epub,
            library::save_bookmark,
            library::delete_local_book,
            library::load_shelves,
            library::create_shelf,
            library::delete_shelf,
            library::rename_shelf,
            library::move_shelves,
            library::shelf_orders,
            library::set_shelf_order,
            library::move_book,
            statistics::load_statistics,
            statistics::save_reading_session,
            statistics::edit_reading_session,
            statistics::delete_reading_sessions,
            statistics::load_all_statistics,
            statistics::clear_statistics_archive,
            sasayaki::sasayaki_match,
            sasayaki::sasayaki_load_match,
            sasayaki::sasayaki_load_playback,
            sasayaki::sasayaki_save_playback,
            sasayaki::sasayaki_audio_chapters,
            transcriber::sasayaki_transcriber_status,
            transcriber::sasayaki_load_transcript,
            transcriber::sasayaki_clear_transcript,
            transcriber::sasayaki_pause_transcription,
            transcriber::sasayaki_transcribe,
            #[cfg(windows)]
            media_controls::media_controls_metadata,
            #[cfg(windows)]
            media_controls::media_controls_playing,
            #[cfg(windows)]
            media_controls::media_controls_clear,
            discord::discord_presence,
            backup::backup_folder,
            backup::restore_folder,
            dict::load_collapsed_dictionaries,
            dict::save_collapsed_dictionaries,
            dict::lookup,
            dict::lookup_kanji,
            dict::list_hachidori_dictionaries,
            hachidori::set_hachidori,
            dict::import_dictionaries,
            dict::update_dictionaries,
            dict::list_dictionaries,
            dict::set_dictionary_enabled,
            dict::set_dictionary_category,
            dict::delete_dictionary,
            dict::reorder_dictionaries,
            fonts::list_fonts,
            fonts::font_weights,
            fonts::import_fonts,
            fonts::download_stroke_order_font,
            fonts::delete_font,
            anki::anki_config,
            anki::anki_get_settings,
            anki::anki_reachable,
            anki::anki_save_settings,
            anki::anki_ping,
            anki::anki_fetch,
            anki::anki_autofill_fields,
            anki::anki_check_duplicates,
            anki::anki_mine,
            anki::anki_show_notes,
            sync::sync_configure,
            sync::sync_connect,
            sync::sync_disconnect,
            sync::sync_clear_cache,
            sync::sync_authenticated,
            sync::sync_oauth_config,
            sync::sync_save_oauth_config,
            sync::sync_clear_oauth_config,
            sync::gdrive::gdrive_sync_start,
            sync::gdrive::gdrive_sync_resume,
            sync::gdrive::gdrive_sync_pause,
            sync::gdrive::gdrive_sync_stop,
            sync::gdrive::gdrive_sync_now,
            sync::gdrive::gdrive_sync_book,
            sync::gdrive::gdrive_attach,
            sync::gdrive::gdrive_sync_state,
            sync::gdrive::gdrive_published_epub,
            sync::gdrive::gdrive_download_all,
            sync::gdrive::gdrive_download_book,
            sync::open_external,
            updater::check_update,
            updater::install_update
        ])
        .setup(|app| {
            use tauri::Manager;
            app.manage(hachidori::Hachidori::new(app.handle().clone()));
            #[cfg(windows)]
            media_controls::set_app_id(&app.config().identifier).ok();
            let mut window_config = app.config().app.windows[0].clone();
            #[cfg(target_os = "linux")]
            apply_saved_window_config(app.handle(), &mut window_config);
            let builder =
                tauri::WebviewWindowBuilder::from_config(app.handle(), &window_config)?;
            #[cfg(windows)]
            let builder = builder.additional_browser_args(media_controls::BROWSER_ARGS);
            #[cfg(target_os = "linux")]
            let builder = builder.initialization_script(media_server::init_script(app.handle()));
            let _window = builder.build()?;
            #[cfg(target_os = "linux")]
            close_watchdog::install(&_window);
            #[cfg(windows)]
            media_controls::init(&_window).ok();

            crash::init(app.handle());
            sync::init(app.handle());
            dict::initialize(app.handle());
            let initial_files = collect_epub_paths(std::env::args_os().skip(1));
            queue_open_files(app.handle(), initial_files);
            Ok(())
        })
        .on_window_event(|_window, _event| {
            #[cfg(target_os = "linux")]
            if let tauri::WindowEvent::CloseRequested { .. } = _event {
                close_watchdog::close_requested(_window);
            }
            #[cfg(target_os = "macos")]
            if let tauri::WindowEvent::CloseRequested { api, .. } = _event {
                use tauri::Emitter;
                api.prevent_close();
                let _ = _window.hide();
                let _ = _window.emit("hoshi://hidden", ());
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|handle, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = &event
                && !EXITING.swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                api.prevent_exit();
                let app = handle.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::timeout(
                        std::time::Duration::from_secs(10),
                        sync::gdrive::manager::pause(),
                    )
                    .await
                    .ok();
                    sync::storage::wait_for_writes();
                    app.exit(0);
                });
            }
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = event {
                use tauri::Manager;
                for window in handle.webview_windows().values() {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            if let tauri::RunEvent::Opened { urls } = &event {
                let paths = collect_epub_paths(urls.iter().filter_map(|u| u.to_file_path().ok()));
                focus_main_window(handle);
                queue_open_files(handle, paths);
            }
        });
}
