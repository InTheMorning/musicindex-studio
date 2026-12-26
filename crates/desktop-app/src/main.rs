//! The Tauri app of musicindex-studio (ADR 0124).
//!
//! The app runs the local API of `studio-desktop` in its own process and
//! opens one window on it. The window has no Tauri command. A close of the
//! window hides it, and the app stays in the tray.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloads;
mod language;
mod links;
#[cfg(target_os = "linux")]
mod linux_page;
mod quit;
#[cfg(target_os = "linux")]
mod renderer;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use studio_core::text::{self, Value};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconId;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{DownloadEvent, NewWindowResponse};
use tauri::{
    AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::oneshot;

use language::language;
use links::{LinkAction, link_action};
use quit::{QuitAction, QuitEvent, QuitState, WorkCount};
use studio_desktop::{OnClose, WindowClose};

const WINDOW_LABEL: &str = "main";
const TITLE: &str = "Music Index Studio";
/// The ID of the tray icon, so that the app can change its menu.
const TRAY_ID: &str = "main";

/// The shutdown signal of the API. "Quit" sends it.
struct Shutdown(Mutex<Option<oneshot::Sender<()>>>);

/// The end of the serve of the API, for "Quit After Write".
struct ApiEnded(Mutex<Option<oneshot::Receiver<()>>>);

/// The collection that opens when the quit ends (ADR 0149 item 14). A
/// canceled quit clears it, so the open collection stays selected.
struct PendingOpen {
    root: PathBuf,
    folder: Mutex<Option<String>>,
}

/// The quit: its state, the work count and the generation of the wait.
struct QuitControl {
    state: Mutex<QuitState>,
    work: studio_desktop::Work,
    /// Each wait gets a number, so that an old watcher ends.
    generation: AtomicU64,
}

impl QuitControl {
    fn count(&self) -> WorkCount {
        WorkCount {
            writes: self.work.writes(),
            uploads: self.work.uploads(),
        }
    }
}

/// The data folder of the app: the folder of `studio-desktop` (ADR 0124 item 11).
fn data_dir() -> Option<PathBuf> {
    studio_desktop::default_data_dir()
}

/// What a close of the window does (ADR 0124 item 29).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CloseStep {
    Hide,
    Quit,
    Ask,
}

/// With no tray host the app has no icon, so a hidden window cannot return.
fn close_step(choice: Option<OnClose>, has_tray_host: bool) -> CloseStep {
    if !has_tray_host {
        return CloseStep::Quit;
    }
    match choice {
        Some(OnClose::Tray) => CloseStep::Hide,
        Some(OnClose::Quit) => CloseStep::Quit,
        None => CloseStep::Ask,
    }
}

/// True when a tray host can show the icon. Only Linux can have no tray.
#[cfg(target_os = "linux")]
fn has_tray_host() -> bool {
    let ask = || -> zbus::Result<bool> {
        let connection = zbus::blocking::Connection::session()?;
        let bus = zbus::blocking::fdo::DBusProxy::new(&connection)?;
        let name = zbus::names::BusName::try_from("org.kde.StatusNotifierWatcher")?;
        Ok(bus.name_has_owner(name)?)
    };
    ask().unwrap_or(false)
}

#[cfg(not(target_os = "linux"))]
fn has_tray_host() -> bool {
    true
}

/// The words of the question at the first close.
struct CloseWords {
    keep: String,
    quit: String,
    cancel: String,
}

impl CloseWords {
    fn new() -> Self {
        Self {
            keep: text::text(language(), "desktop-close-keep", &[]),
            quit: text::text(language(), "desktop-close-quit", &[]),
            cancel: text::text(language(), "desktop-cancel", &[]),
        }
    }

    /// The question has a cancel button. With two buttons, the dialog plugin
    /// gives the second label for a closed dialog, and the app would quit.
    fn buttons(&self) -> MessageDialogButtons {
        MessageDialogButtons::YesNoCancelCustom(
            self.keep.clone(),
            self.quit.clone(),
            self.cancel.clone(),
        )
    }

    /// The choice of an answer. "Cancel" and a closed dialog give none.
    fn choice(&self, result: &MessageDialogResult) -> Option<OnClose> {
        match result {
            MessageDialogResult::Yes => Some(OnClose::Tray),
            MessageDialogResult::No => Some(OnClose::Quit),
            MessageDialogResult::Custom(label) if *label == self.keep => Some(OnClose::Tray),
            MessageDialogResult::Custom(label) if *label == self.quit => Some(OnClose::Quit),
            _ => None,
        }
    }
}

/// Ask what a close does, keep the answer, and apply it (ADR 0376 item 131).
/// "Cancel" or a dialog that the user closes changes nothing, and the window
/// stays.
fn ask_about_close(app: &AppHandle, window: &WebviewWindow, choice: WindowClose) {
    let handle = app.clone();
    let hidden = window.clone();
    let words = CloseWords::new();
    app.dialog()
        .message(text::text(language(), "desktop-close-message", &[]))
        .title(text::text(language(), "desktop-close-title", &[]))
        .buttons(words.buttons())
        .show_with_result(move |result| {
            let Some(answer) = words.choice(&result) else {
                return;
            };
            // A failed write asks again at the next close.
            let _ = choice.write(answer);
            match answer {
                OnClose::Tray => {
                    let _ = hidden.hide();
                }
                OnClose::Quit => handle_quit(&handle, QuitEvent::Quit),
            }
        });
}

/// Show the window of the app and give it the focus.
fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Send the shutdown signal of the API.
fn signal_shutdown(app: &AppHandle) {
    if let Some(shutdown) = app.try_state::<Shutdown>()
        && let Ok(mut sender) = shutdown.0.lock()
        && let Some(sender) = sender.take()
    {
        let _ = sender.send(());
    }
}

/// The collection that the quit opens, if any.
fn pending_open(app: &AppHandle) -> Option<String> {
    let pending = app.try_state::<PendingOpen>()?;
    pending.folder.lock().ok()?.clone()
}

/// Keep or clear the collection that waits to open, after one quit event.
fn update_pending_open(app: &AppHandle, event: QuitEvent, action: QuitAction) {
    if let Some(pending) = app.try_state::<PendingOpen>()
        && let Ok(mut folder) = pending.folder.lock()
    {
        *folder = quit::pending_after(event, action, folder.take());
    }
}

/// The words of the quit. They name a change of collection while one waits.
fn quit_words(app: &AppHandle) -> quit::QuitWords {
    quit::words(pending_open(app).is_some(), language())
}

/// Start the quit that opens a different collection: the rules of "Quit"
/// apply to a write that runs (ADR 0149 item 14).
fn open_collection(app: &AppHandle, folder: String) {
    if let Some(pending) = app.try_state::<PendingOpen>()
        && let Ok(mut slot) = pending.folder.lock()
    {
        *slot = Some(folder);
    }
    handle_quit(app, QuitEvent::Quit);
}

/// End the process: a pending open selects its collection and restarts the
/// app. If the selection fails, the app ends and the next start opens the
/// collection from before.
fn finish(app: &AppHandle) {
    if let (Some(folder), Some(pending)) = (pending_open(app), app.try_state::<PendingOpen>()) {
        match studio_core::collections::Collections::new(&pending.root).set_open(&folder) {
            Ok(()) => {
                app.request_restart();
                return;
            }
            Err(error) => {
                eprintln!("musicindex-studio-desktop: the collection did not change: {error}");
            }
        }
    }
    app.exit(0);
}

/// Send the shutdown signal, then end the app with no wait (ADR 0124
/// items 9 and 19). A restart with no work waits for the end of the API, so
/// that the new process gets the same port.
fn end_now(app: &AppHandle) {
    let idle = app
        .try_state::<QuitControl>()
        .is_some_and(|control| control.count().is_idle());
    if idle && pending_open(app).is_some() {
        stop_api_and_end(app);
        return;
    }
    signal_shutdown(app);
    finish(app);
}

/// Send the shutdown signal, wait for each request that started, then end
/// the app (ADR 0124 item 20).
fn stop_api_and_end(app: &AppHandle) {
    signal_shutdown(app);
    let ended = app
        .try_state::<ApiEnded>()
        .and_then(|ended| ended.0.lock().ok().and_then(|mut r| r.take()));
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(ended) = ended {
            let _ = ended.await;
        }
        finish(&handle);
    });
}

/// The menu of the tray while the app runs (ADR 0124 item 9).
fn normal_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let open = open_item(app)?;
    let quit = text::text(language(), "desktop-tray-quit", &[]);
    let quit_item = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    Menu::with_items(app, &[&open, &quit_item])
}

/// The tray item that shows the window. Each menu of the tray has it.
fn open_item(app: &AppHandle) -> tauri::Result<MenuItem<tauri::Wry>> {
    let open = text::text(language(), "desktop-tray-open", &[]);
    MenuItem::with_id(app, "open", open, true, None::<&str>)
}

/// The menu of the tray while the app waits for the work (ADR 0124 item 20).
fn waiting_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let words = quit_words(app);
    let note = MenuItem::with_id(app, "waiting", words.waiting, false, None::<&str>)?;
    let open = open_item(app)?;
    let now = MenuItem::with_id(app, "quit_now", words.now, true, None::<&str>)?;
    Menu::with_items(app, &[&note, &open, &now])
}

/// Change the menu of the tray. The change runs on the main thread.
fn set_tray_menu(app: &AppHandle, waiting: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let menu = if waiting {
            waiting_menu(&handle)
        } else {
            normal_menu(&handle)
        };
        if let (Ok(menu), Some(tray)) = (menu, handle.tray_by_id(&TrayIconId::new(TRAY_ID))) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

/// Show the dialog of the system. Its answer is a quit event.
fn show_quit_dialog(app: &AppHandle, work: WorkCount) {
    let handle = app.clone();
    let words = quit_words(app);
    app.dialog()
        .message(words.message.clone())
        .title(quit::dialog_title(work, language()))
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::YesNoCancelCustom(
            words.after_write.clone(),
            words.now.clone(),
            words.cancel.clone(),
        ))
        .show_with_result(move |result| {
            let event = match result {
                MessageDialogResult::Yes => QuitEvent::QuitAfterWrite,
                MessageDialogResult::No => QuitEvent::QuitNow,
                MessageDialogResult::Custom(label) => quit::event_for_label(&label, &words),
                MessageDialogResult::Ok | MessageDialogResult::Cancel => QuitEvent::Cancel,
            };
            handle_quit(&handle, event);
        });
}

/// Read the work each second. When no work runs, the quit goes on. The
/// watcher ends when a newer wait starts or the wait ends.
fn watch_work(app: &AppHandle, generation: u64) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let Some(control) = handle.try_state::<QuitControl>() else {
                return;
            };
            if control.generation.load(Ordering::SeqCst) != generation {
                return;
            }
            let waiting = control.state.lock().is_ok_and(|s| *s == QuitState::Waiting);
            if !waiting {
                return;
            }
            if control.count().is_idle() {
                handle_quit(&handle, QuitEvent::NoWork);
                return;
            }
        }
    });
}

/// Apply one quit event: take the next state, then do the action.
fn handle_quit(app: &AppHandle, event: QuitEvent) {
    let Some(control) = app.try_state::<QuitControl>() else {
        end_now(app);
        return;
    };
    let work = control.count();
    let (before, action) = {
        let Ok(mut state) = control.state.lock() else {
            return;
        };
        let before = *state;
        let (next, action) = quit::step(work, before, event);
        *state = next;
        (before, action)
    };
    match action {
        QuitAction::EndNow => end_now(app),
        QuitAction::ShowDialog => show_quit_dialog(app, work),
        QuitAction::Wait => {
            if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
                let _ = window.hide();
            }
            set_tray_menu(app, true);
            let generation = control.generation.fetch_add(1, Ordering::SeqCst) + 1;
            watch_work(app, generation);
        }
        QuitAction::StopApiAndEnd => stop_api_and_end(app),
        QuitAction::Continue => {
            update_pending_open(app, event, action);
            if before == QuitState::Waiting && event == QuitEvent::OpenStudio {
                set_tray_menu(app, false);
            }
        }
    }
}

/// Show an error in a dialog, then end the app. The text holds no address.
fn fail(app: &AppHandle, message: &str) {
    let handle = app.clone();
    app.dialog()
        .message(message)
        .title(TITLE)
        .kind(MessageDialogKind::Error)
        .buttons(MessageDialogButtons::Ok)
        .show(move |_| handle.exit(1));
}

fn open_outside(app: &AppHandle, address: &Url) {
    // On Linux, the opener starts xdg-open or gio of the host. The AppImage
    // does not hold them, so the app tells the user when none starts
    // (musicindex ADR 0084 R-PACKAGE-4 item 2, ADR 0216). The window stays
    // as it is.
    if app
        .opener()
        .open_url(address.as_str(), None::<&str>)
        .is_err()
    {
        app.dialog()
            .message(text::text(
                language(),
                "desktop-link-not-opened",
                &[("address", Value::Text(address.as_str()))],
            ))
            .title(TITLE)
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::Ok)
            .show(|_| {});
    }
}

fn build_window(
    app: &AppHandle,
    ui_url: &str,
    window_close: WindowClose,
    dropped: studio_desktop::DroppedFiles,
) -> Result<WebviewWindow, String> {
    let address = Url::parse(ui_url).map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    let token = linux_page::token_of(&address);
    #[cfg(not(target_os = "linux"))]
    let _ = dropped;
    let origin = address.origin();
    let navigation_origin = origin.clone();
    let navigation_app = app.clone();
    let window_app = app.clone();
    let saved_paths = app.state::<studio_desktop::SavedExports>().inner().clone();
    let planned: Mutex<HashMap<String, PathBuf>> = Mutex::new(HashMap::new());
    let builder = WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::External(address))
        .title(TITLE)
        .inner_size(1280.0, 860.0);
    // `WebKitGTK` gives the page no file from a drop, so on Linux the app gets
    // the drop. Each other system gives it to the page (ADR 0124 items 4 and 23).
    #[cfg(target_os = "linux")]
    let builder = builder.initialization_script(linux_page::SCRIPT);
    #[cfg(not(target_os = "linux"))]
    let builder = builder.disable_drag_drop_handler();
    let window = builder
        .on_navigation(
            move |target| match link_action(&navigation_origin, target, false) {
                LinkAction::Keep => true,
                LinkAction::OpenOutside => {
                    open_outside(&navigation_app, target);
                    false
                }
                LinkAction::Block => false,
            },
        )
        .on_new_window(move |target, _features| {
            if link_action(&origin, &target, true) == LinkAction::OpenOutside {
                open_outside(&window_app, &target);
            }
            NewWindowResponse::Deny
        })
        .on_download(move |webview, event| {
            match event {
                DownloadEvent::Requested { url, destination } => {
                    let Some(dir) = downloads::downloads_dir() else {
                        return false;
                    };
                    let name = destination.file_name().map_or_else(
                        || "download".to_string(),
                        |n| n.to_string_lossy().into_owned(),
                    );
                    *destination = downloads::free_path(&dir, &name, std::path::Path::exists);
                    if let Ok(mut planned) = planned.lock() {
                        planned.insert(url.to_string(), destination.clone());
                    }
                }
                DownloadEvent::Finished { url, path, success } => {
                    let planned_path = planned
                        .lock()
                        .ok()
                        .and_then(|mut planned| planned.remove(url.as_str()));
                    let saved = path.or(planned_path);
                    if success && let Some(path) = saved && saved_paths.record(path.clone()).is_ok() {
                            let name = path.file_name().map(|name| name.to_string_lossy());
                            let detail = serde_json::json!({ "path": path, "name": name });
                            let _ = webview.eval(format!(
                                "window.dispatchEvent(new CustomEvent('studio-file-saved', {{detail: {detail}}}));"
                            ));
                    } else {
                        let error = text::text(language(), "desktop-download-failed", &[]);
                        let detail = serde_json::json!({ "error": error });
                        let _ = webview.eval(format!(
                            "window.dispatchEvent(new CustomEvent('studio-file-saved', {{detail: {detail}}}));"
                        ));
                    }
                }
                _ => {}
            }
            true
        })
        .build()
        .map_err(|e| e.to_string())?;
    let hidden = window.clone();
    let notice_app = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let tray =
                notice_app.tray_by_id(&TrayIconId::new(TRAY_ID)).is_some() && has_tray_host();
            match close_step(window_close.read(), tray) {
                CloseStep::Hide => {
                    let _ = hidden.hide();
                }
                CloseStep::Quit => handle_quit(&notice_app, QuitEvent::Quit),
                CloseStep::Ask => ask_about_close(&notice_app, &hidden, window_close.clone()),
            }
        }
        #[cfg(target_os = "linux")]
        if let WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, position }) = event {
            linux_page::give_drop(&hidden, &dropped, &token, paths, *position);
        }
    });
    Ok(window)
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = normal_menu(app)?;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                show_window(app);
                handle_quit(app, QuitEvent::OpenStudio);
            }
            "quit" => handle_quit(app, QuitEvent::Quit),
            "quit_now" => handle_quit(app, QuitEvent::QuitNow),
            _ => {}
        })
        // ADR 0124 item 8: a left click opens the window, as "Open Studio" does.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                show_window(app);
                handle_quit(app, QuitEvent::OpenStudio);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Connect the save sheet and the file manager to the local API.
fn set_file_actions(app: &AppHandle, options: &mut studio_desktop::StartOptions) {
    app.manage(options.saved_paths.clone());
    let save_app = app.clone();
    options.file_saver = Some(std::sync::Arc::new(move |name| {
        let save_app = save_app.clone();
        Box::pin(async move {
            let (sender, receiver) = oneshot::channel();
            let mut dialog = save_app.dialog().file();
            if let Some(dir) = downloads::downloads_dir() {
                let path =
                    downloads::free_path(&dir, &name.to_string_lossy(), std::path::Path::exists);
                if let Some(name) = path.file_name() {
                    dialog = dialog.set_file_name(name.to_string_lossy());
                }
                dialog = dialog.set_directory(dir);
            } else {
                dialog = dialog.set_file_name(name.to_string_lossy());
            }
            dialog.save_file(move |chosen| {
                let path = chosen.and_then(|file| file.into_path().ok());
                let _ = sender.send(path);
            });
            receiver.await.ok().flatten()
        })
    }));
    let reveal_app = app.clone();
    options.folder_reveal = Some(std::sync::Arc::new(move |path| {
        // Technical choice: Open a saved folder and select a saved file.
        let opener = reveal_app.opener();
        if path.is_dir() {
            opener.open_path(path.to_string_lossy(), None::<&str>)
        } else {
            opener.reveal_item_in_dir(path)
        }
        .map_err(|error| error.to_string())
    }));
}

/// The message for a start that stops with an error. The cause is English
/// (musicindex ADR 0162 R-LANG-4 item 4).
fn start_failed(cause: &str) -> String {
    text::text(
        language(),
        "desktop-start-failed",
        &[("cause", Value::Text(cause))],
    )
}

/// The message of a second start of the app.
fn already_running() -> String {
    text::text(language(), "desktop-start-running", &[])
}

/// Start the API, then open the window and the tray.
fn setup(app: &AppHandle) -> Result<(), String> {
    let root =
        data_dir().ok_or_else(|| text::text(language(), "desktop-start-no-data-folder", &[]))?;
    // The move of an earlier data folder comes first (ADR 0149 items 1 to 3).
    let data_dir = studio_desktop::prepare_default_folder(&root).map_err(|e| {
        if e.already_running() {
            already_running()
        } else {
            start_failed(&e.to_string())
        }
    })?;
    app.manage(PendingOpen {
        root: root.clone(),
        folder: Mutex::new(None),
    });
    let open_folder = data_dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let open_handle = app.clone();
    let on_open: studio_desktop::OnOpen = std::sync::Arc::new(move |folder| {
        open_collection(&open_handle, folder);
    });
    let collections = studio_desktop::CollectionsPlace::new(&root, &open_folder, on_open);
    let (sender, receiver) = oneshot::channel::<()>();
    let started = tauri::async_runtime::block_on(async {
        let listener = studio_desktop::bind(None)
            .await
            .map_err(|e| start_failed(&e.to_string()))?;
        let mut options = studio_desktop::StartOptions::new(&data_dir);
        options.has_window = true;
        options.app_folder = Some(root.clone());
        options.collections = Some(collections);
        let dialog_app = app.clone();
        options.folder_picker = Some(std::sync::Arc::new(move |library_root| {
            let dialog_app = dialog_app.clone();
            Box::pin(async move {
                let (sender, receiver) = oneshot::channel();
                dialog_app
                    .dialog()
                    .file()
                    .set_directory(library_root)
                    .pick_folder(move |chosen| {
                        let path = chosen.and_then(|file| file.into_path().ok());
                        let _ = sender.send(path);
                    });
                receiver.await.ok().flatten()
            })
        }));
        set_file_actions(app, &mut options);
        let shutdown = async {
            let _ = receiver.await;
        };
        studio_desktop::start(&options, listener, shutdown).map_err(|e| {
            // With no D-Bus, the single instance plugin does not find the
            // first app. The lock of the data folder then stops this start.
            if e.already_running() {
                already_running()
            } else {
                start_failed(&e.to_string())
            }
        })
    })?;
    let (ended_sender, ended_receiver) = oneshot::channel::<()>();
    app.manage(Shutdown(Mutex::new(Some(sender))));
    app.manage(ApiEnded(Mutex::new(Some(ended_receiver))));
    app.manage(QuitControl {
        state: Mutex::new(QuitState::Running),
        work: started.work,
        generation: AtomicU64::new(0),
    });
    let serve = started.serve;
    tauri::async_runtime::spawn(async move {
        if let Err(error) = serve.await {
            eprintln!("musicindex-studio-desktop: the API stopped: {error}");
        }
        let _ = ended_sender.send(());
    });
    build_window(app, &started.ui_url, started.window_close, started.dropped)
        .map_err(|e| start_failed(&e))?;
    // A desktop with no tray host gives an error here. The app works without
    // an icon, and a close then quits (ADR 0124 item 29).
    if let Err(error) = build_tray(app) {
        eprintln!("musicindex-studio-desktop: no tray icon: {error}");
    }
    Ok(())
}

fn main() {
    // ADR 0104 item 1: this call comes first.
    studio_desktop::harden_process();
    // musicindex ADR 0083 R-VERSION-3: the status route gives the build
    // values of this binary.
    studio_desktop::set_build_info(musicindex_build_info::build_info!("Music Index Studio"));
    #[cfg(target_os = "linux")]
    renderer::restart_if_necessary();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_window(app);
        }))
        // The default plugin adds a page script that catches a click on a
        // link with `target="_blank"` and calls a Tauri command. The window
        // has no command (ADR 0124 item 2), so the click did nothing. Without
        // the script, `on_new_window` gets the link (ADR 0124 item 5).
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Err(error) = setup(app.handle()) {
                fail(app.handle(), &error);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the Tauri app must build from its configuration");
    app.run(|_app, event| {
        // A close of the last window does not end the app (ADR 0124 item 7).
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_close_follows_the_choice_and_quits_with_no_tray() {
        use super::{CloseStep, OnClose, close_step};
        let message = "ADR 0124 item 29: with no tray host a close quits, and no choice asks. Check close_step in main.rs.";
        assert_eq!(close_step(None, true), CloseStep::Ask, "{message}");
        assert_eq!(
            close_step(Some(OnClose::Tray), true),
            CloseStep::Hide,
            "{message}"
        );
        assert_eq!(
            close_step(Some(OnClose::Quit), true),
            CloseStep::Quit,
            "{message}"
        );
        assert_eq!(close_step(None, false), CloseStep::Quit, "{message}");
        assert_eq!(
            close_step(Some(OnClose::Tray), false),
            CloseStep::Quit,
            "{message}"
        );
    }

    #[test]
    fn a_closed_question_makes_no_choice() {
        use super::{CloseWords, MessageDialogButtons, MessageDialogResult, OnClose};
        let words = CloseWords::new();
        let message = "ADR 0376 item 131: a closed question at the first close changes nothing. Keep the three buttons of CloseWords in main.rs.";
        let MessageDialogButtons::YesNoCancelCustom(yes, no, closed) = words.buttons() else {
            panic!("{message}");
        };
        // The plugin gives the third label for a closed dialog.
        assert_eq!(
            [yes, no, closed],
            ["Keep in Tray", "Quit on Close", "Cancel"],
            "{message}"
        );
        let label = |label: &str| words.choice(&MessageDialogResult::Custom(label.to_owned()));
        assert_eq!(label("Keep in Tray"), Some(OnClose::Tray), "{message}");
        assert_eq!(label("Quit on Close"), Some(OnClose::Quit), "{message}");
        assert_eq!(label("Cancel"), None, "{message}");
        assert_eq!(
            words.choice(&MessageDialogResult::Cancel),
            None,
            "{message}"
        );
    }

    #[test]
    fn each_text_of_main_has_its_english_text() {
        use studio_core::text::{self, Value};
        for (key, english) in [
            ("desktop-tray-open", "Open Studio"),
            ("desktop-tray-quit", "Quit"),
            ("desktop-close-title", "Keep Studio running in the tray?"),
            (
                "desktop-close-message",
                "A connected app can only write while Studio runs. You can change this in Settings.",
            ),
            ("desktop-close-keep", "Keep in Tray"),
            ("desktop-close-quit", "Quit on Close"),
            (
                "desktop-start-no-data-folder",
                "Studio could not start. The system has no application data folder.",
            ),
            (
                "desktop-download-failed",
                "The download of the file did not complete.",
            ),
        ] {
            assert_eq!(text::text(super::language(), key, &[]), english, "{key}");
        }
        assert_eq!(super::already_running(), "Studio is already running.");
        assert_eq!(
            super::start_failed("the cause"),
            "Studio could not start. the cause"
        );
        let address = "https://example.org/a";
        assert_eq!(
            text::text(
                super::language(),
                "desktop-link-not-opened",
                &[("address", Value::Text(address))],
            ),
            format!(
                "Studio could not open this address in your browser:\n{address}\n\nOn Linux, Studio uses the program xdg-open for links. Install the package xdg-utils, then try again."
            )
        );
    }

    #[test]
    fn the_opener_plugin_adds_no_link_script() {
        // rc.27 check finding 5: the link script of the plugin stopped each
        // click on "Open on musicindex.org".
        let source = include_str!("main.rs");
        let default_plugin = ["tauri_plugin_opener", "::init()"].concat();
        assert!(
            !source.contains(&default_plugin) && source.contains(".open_js_links_on_click(false)"),
            "ADR 0124 items 2 and 5: the page has no Tauri command, so the link script of the opener plugin stops each click on a target=_blank link. Build the plugin with tauri_plugin_opener::Builder::new().open_js_links_on_click(false)."
        );
    }

    #[test]
    fn the_program_name_and_the_desktop_file_agree() {
        // rc.27 check finding 6: the program had the name of the Cargo
        // package. The window class follows the program name, so the desktop
        // file must use the same name in two lines.
        let name = "musicindex-studio-desktop";
        let cargo = include_str!("../Cargo.toml");
        let desktop = include_str!("../../../packaging/arch/musicindex-studio.desktop");
        let fix = "ADR 0226 items 5 and 6: the [[bin]] name of crates/desktop-app/Cargo.toml, Exec and StartupWMClass of packaging/arch/musicindex-studio.desktop must all be musicindex-studio-desktop. Change the three lines together.";
        assert!(
            cargo.contains(&format!("[[bin]]\nname = \"{name}\"")),
            "{fix}"
        );
        assert!(
            desktop.lines().any(|line| line == format!("Exec={name}")),
            "{fix}"
        );
        assert!(
            desktop
                .lines()
                .any(|line| line == format!("StartupWMClass={name}")),
            "{fix}"
        );
    }

    #[test]
    fn the_app_uses_the_data_folder_of_studio_desktop() {
        let folder = super::data_dir().expect("the test computer must have a data folder");
        assert_eq!(
            Some(folder.clone()),
            studio_desktop::default_data_dir(),
            "ADR 0124 item 11: the app must use default_data_dir() of studio-desktop."
        );
        assert!(
            folder.to_string_lossy().contains("musicindex-studio"),
            "ADR 0124 item 11: the data folder must be the folder musicindex-studio."
        );
    }
}
