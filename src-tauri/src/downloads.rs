//! File downloads from the ERP (reports, exports) are saved to ~/Downloads
//! (wry picks a unique name) and revealed in Finder when finished.

use std::{collections::HashMap, path::PathBuf, sync::Mutex};

use tauri::{webview::DownloadEvent, Manager, Webview};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;

#[derive(Default)]
pub struct PendingDownloads(Mutex<HashMap<String, PathBuf>>);

pub fn on_download(webview: Webview, event: DownloadEvent<'_>) -> bool {
    let pending = webview.state::<PendingDownloads>();
    match event {
        DownloadEvent::Requested { url, destination } => {
            if let Ok(mut map) = pending.0.lock() {
                map.insert(url.to_string(), destination.clone());
            }
        }
        DownloadEvent::Finished { url, success, .. } => {
            let path = pending.0.lock().ok().and_then(|mut map| map.remove(url.as_str()));
            report_finished(&webview, path, success);
        }
        _ => {}
    }
    true
}

fn report_finished(webview: &Webview, path: Option<PathBuf>, success: bool) {
    let app = webview.app_handle();
    if !success {
        app.dialog()
            .message("The file could not be downloaded. Please try again.")
            .title("Download failed")
            .kind(MessageDialogKind::Error)
            .show(|_| {});
        return;
    }
    if let Some(path) = path {
        if let Err(err) = app.opener().reveal_item_in_dir(&path) {
            eprintln!("could not reveal {}: {err}", path.display());
        }
    }
}
