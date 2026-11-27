//! Over-the-air updates via tauri-plugin-updater (signed, served from GitHub Releases).

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::{Update, UpdaterExt};

#[cfg(target_os = "macos")]
use crate::install_location;
use crate::window::{main_window, APP_TITLE};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckMode {
    /// Launch check: only speaks up when an update exists.
    Silent,
    /// "Check for Updates…" menu item: always reports the outcome.
    Interactive,
}

static BUSY: AtomicBool = AtomicBool::new(false);

pub fn spawn_check(app: AppHandle, mode: CheckMode) {
    #[cfg(target_os = "macos")]
    if let Some(bundle) = install_location::bundle_needing_move() {
        install_location::prompt_move(app, bundle);
        return;
    }
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        match check(&app).await {
            Ok(Some(update)) => prompt_install(app, update),
            Ok(None) => {
                BUSY.store(false, Ordering::SeqCst);
                if mode == CheckMode::Interactive {
                    let version = app.package_info().version.to_string();
                    info(&app, "No updates", &format!("You're using the latest version ({version})."));
                }
            }
            Err(err) => {
                BUSY.store(false, Ordering::SeqCst);
                eprintln!("update check failed: {err}");
                if mode == CheckMode::Interactive {
                    error(&app, "Could not check for updates. Please check your internet connection.");
                }
            }
        }
    });
}

async fn check(app: &AppHandle) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater()?.check().await
}

fn prompt_install(app: AppHandle, update: Update) {
    if cfg!(feature = "e2e-autoinstall") {
        tauri::async_runtime::spawn(install(app, update));
        return;
    }
    let notes = update.body.clone().filter(|b| !b.trim().is_empty());
    let message = format!(
        "{APP_TITLE} {} is available (you have {}).{}\n\nInstall it now? The app will restart.",
        update.version,
        update.current_version,
        notes.map(|n| format!("\n\nWhat's new:\n{n}")).unwrap_or_default(),
    );
    let dialog_app = app.clone();
    app.dialog()
        .message(message)
        .title("Update available")
        .buttons(MessageDialogButtons::OkCancelCustom("Install & Restart".into(), "Later".into()))
        .show(move |accepted| {
            if accepted {
                tauri::async_runtime::spawn(install(dialog_app, update));
            } else {
                BUSY.store(false, Ordering::SeqCst);
            }
        });
}

async fn install(app: AppHandle, update: Update) {
    set_title(&app, &format!("{APP_TITLE} — downloading update…"));
    match update.download_and_install(|_, _| {}, || {}).await {
        Ok(()) => app.restart(),
        Err(err) => {
            BUSY.store(false, Ordering::SeqCst);
            eprintln!("update install failed: {err}");
            set_title(&app, APP_TITLE);
            error(&app, "The update could not be installed. Please try again later.");
        }
    }
}

fn set_title(app: &AppHandle, title: &str) {
    if let Some(window) = main_window(app) {
        let _ = window.set_title(title);
    }
}

fn info(app: &AppHandle, title: &str, message: &str) {
    app.dialog().message(message).title(title).show(|_| {});
}

fn error(app: &AppHandle, message: &str) {
    app.dialog()
        .message(message)
        .title("Update error")
        .kind(MessageDialogKind::Error)
        .show(|_| {});
}
