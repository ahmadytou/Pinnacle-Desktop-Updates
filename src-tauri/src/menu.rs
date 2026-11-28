//! Default macOS menu (keeps Edit → Copy/Paste etc.) plus app-specific items.

use tauri::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Manager, Wry,
};

use crate::{
    updater::{self, CheckMode},
    window::{main_window, HomeUrl},
};

const CHECK_UPDATES: &str = "check-updates";
const SWITCH_COMPANY: &str = "switch-company";
const RELOAD: &str = "reload";
const HOME: &str = "home";

pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::default(app)?;
    let items = menu.items()?;

    let check_updates = MenuItem::with_id(app, CHECK_UPDATES, "Check for Updates…", true, None::<&str>)?;
    let switch_company = MenuItem::with_id(app, SWITCH_COMPANY, "Switch Company…", true, None::<&str>)?;
    if let Some(app_menu) = items.first().and_then(|item| item.as_submenu()) {
        app_menu.insert(&check_updates, 1)?;
        app_menu.insert(&switch_company, 2)?;
    }

    let reload = MenuItem::with_id(app, RELOAD, "Reload Page", true, Some("CmdOrCtrl+R"))?;
    let home = MenuItem::with_id(app, HOME, "Go to Home", true, Some("CmdOrCtrl+Shift+H"))?;
    let separator = PredefinedMenuItem::separator(app)?;
    let view = items
        .iter()
        .filter_map(|item| item.as_submenu())
        .find(|submenu| submenu.text().is_ok_and(|text| text == "View"));
    match view {
        Some(view) => view.prepend_items(&[&reload, &home, &separator])?,
        None => menu.append(&Submenu::with_items(app, "View", true, &[&reload, &home])?)?,
    }

    Ok(menu)
}

pub fn handle_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        CHECK_UPDATES => updater::spawn_check(app.clone(), CheckMode::Interactive),
        RELOAD => {
            if let Some(window) = main_window(app) {
                let _ = window.eval("window.location.reload()");
            }
        }
        HOME => navigate_home(app, None),
        SWITCH_COMPANY => navigate_home(app, Some("switch=1")),
        _ => {}
    }
}

/// Opens the bundled loader page; with `switch=1` it shows the Company Code screen.
fn navigate_home(app: &AppHandle, query: Option<&str>) {
    let Some(window) = main_window(app) else { return };
    let mut home = app.state::<HomeUrl>().0.clone();
    home.set_query(query);
    if let Err(err) = window.navigate(home) {
        eprintln!("could not open the home page: {err}");
    }
}
