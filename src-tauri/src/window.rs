//! Main window (loads the bundled loader page, which then opens the ERP site)
//! and popup windows opened by the ERP via `window.open` / `target="_blank"`.

use std::sync::atomic::{AtomicUsize, Ordering};

use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry,
};

use crate::downloads;

pub const MAIN_LABEL: &str = "main";
pub const APP_TITLE: &str = "Pinnacle ERP";

const MAIN_SIZE: (f64, f64) = (1366.0, 860.0);
const MAIN_MIN_SIZE: (f64, f64) = (1024.0, 680.0);
const POPUP_SIZE: (f64, f64) = (1100.0, 780.0);

static POPUP_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// URL of the bundled loader page; navigating here re-runs the connectivity check.
pub struct HomeUrl(pub Url);

pub fn create_main(app: &AppHandle) -> tauri::Result<()> {
    let popup_app = app.clone();
    let window = WebviewWindowBuilder::new(app, MAIN_LABEL, WebviewUrl::App("index.html".into()))
        .title(APP_TITLE)
        .inner_size(MAIN_SIZE.0, MAIN_SIZE.1)
        .min_inner_size(MAIN_MIN_SIZE.0, MAIN_MIN_SIZE.1)
        .center()
        .on_new_window(move |url, features| open_popup(&popup_app, url, features))
        .on_download(downloads::on_download)
        .build()?;

    app.manage(HomeUrl(window.url()?));
    Ok(())
}

pub fn main_window(app: &AppHandle) -> Option<WebviewWindow<Wry>> {
    app.get_webview_window(MAIN_LABEL)
}

/// Popups share the main webview's configuration (and therefore the login session).
fn open_popup(app: &AppHandle, url: Url, features: NewWindowFeatures) -> NewWindowResponse<Wry> {
    let label = format!("popup-{}", POPUP_COUNTER.fetch_add(1, Ordering::Relaxed));
    let blank = WebviewUrl::External("about:blank".parse().expect("valid url"));
    let built = WebviewWindowBuilder::new(app, label, blank)
        .title(APP_TITLE)
        .inner_size(POPUP_SIZE.0, POPUP_SIZE.1)
        .window_features(features)
        .on_document_title_changed(|webview, title| {
            let _ = webview.set_title(if title.is_empty() { APP_TITLE } else { &title });
        })
        .on_download(downloads::on_download)
        .build();

    match built {
        Ok(window) => NewWindowResponse::Create { window },
        Err(err) => {
            eprintln!("failed to open popup for {url}: {err}");
            NewWindowResponse::Deny
        }
    }
}
