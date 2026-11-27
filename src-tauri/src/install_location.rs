//! Updates can only be installed when the app lives somewhere writable, e.g. /Applications.
//! When a client opens the app straight from the .dmg (path under /Volumes) or macOS runs it
//! from a read-only "App Translocation" copy, offer to move it into /Applications.

use std::{
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
    process::Command,
};

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::window::APP_TITLE;

const APPLICATIONS_DIR: &str = "/Applications";

/// The running `.app` bundle, if it can't update itself in place.
pub fn bundle_needing_move() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bundle = bundle_root(&exe)?;
    needs_move(&bundle).then_some(bundle)
}

fn bundle_root(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|path| path.extension().is_some_and(|ext| ext == "app"))
        .map(Path::to_path_buf)
}

fn needs_move(bundle: &Path) -> bool {
    let path = bundle.to_string_lossy();
    path.contains("/AppTranslocation/") || path.starts_with("/Volumes/")
}

pub fn prompt_move(app: AppHandle, bundle: PathBuf) {
    if cfg!(feature = "e2e-autoinstall") {
        tauri::async_runtime::spawn_blocking(move || relaunch_from_applications(app, &bundle));
        return;
    }
    let message = format!(
        "{APP_TITLE} is running from the installer, so it can't install updates.\n\n\
         Move it to the Applications folder now? It will reopen from there."
    );
    let dialog_app = app.clone();
    app.dialog()
        .message(message)
        .title("Move to Applications")
        .buttons(MessageDialogButtons::OkCancelCustom("Move to Applications".into(), "Not Now".into()))
        .show(move |accepted| {
            if accepted {
                tauri::async_runtime::spawn_blocking(move || relaunch_from_applications(dialog_app, &bundle));
            }
        });
}

fn relaunch_from_applications(app: AppHandle, bundle: &Path) {
    let result = install_into_applications(bundle)
        .and_then(|installed| Command::new("/usr/bin/open").arg("-n").arg(&installed).spawn());
    match result {
        Ok(_) => app.exit(0),
        Err(err) => show_manual_steps(&app, &err.to_string()),
    }
}

/// Copies the bundle to /Applications (an existing copy is reused, never deleted) and returns its path.
fn install_into_applications(bundle: &Path) -> io::Result<PathBuf> {
    let name = bundle
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "bundle has no name"))?;
    let applications = applications_dir();
    let destination = applications.join(name);
    if destination.exists() {
        return Ok(destination);
    }

    let staging = applications.join(format!(".{}.installing", name.to_string_lossy()));
    run("/usr/bin/ditto", &[bundle.as_os_str(), staging.as_os_str()])?;
    std::fs::rename(&staging, &destination)?;
    // The user already approved this app in Gatekeeper. Without dropping the quarantine flag
    // on our own copy, macOS would translocate it again (the same approach LetsMove uses).
    run("/usr/bin/xattr", &[OsStr::new("-dr"), OsStr::new("com.apple.quarantine"), destination.as_os_str()])?;
    Ok(destination)
}

fn applications_dir() -> PathBuf {
    // Test builds only: lets the unattended e2e run install somewhere other than /Applications.
    #[cfg(feature = "e2e-autoinstall")]
    if let Ok(dir) = std::env::var("PINNACLE_E2E_APPS_DIR") {
        return PathBuf::from(dir);
    }
    PathBuf::from(APPLICATIONS_DIR)
}

fn run(program: &str, args: &[&OsStr]) -> io::Result<()> {
    let status = Command::new(program).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{program} exited with {status}")))
    }
}

fn show_manual_steps(app: &AppHandle, reason: &str) {
    eprintln!("move to Applications failed: {reason}");
    app.dialog()
        .message(format!(
            "{APP_TITLE} could not be moved automatically.\n\n\
             Please quit the app, drag it from the installer window into the Applications folder, \
             and open it from Applications."
        ))
        .title("Move to Applications")
        .kind(MessageDialogKind::Warning)
        .show(|_| {});
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_bundle_root_from_executable() {
        let exe = Path::new("/Applications/Pinnacle ERP.app/Contents/MacOS/Pinnacle ERP");
        assert_eq!(bundle_root(exe), Some(PathBuf::from("/Applications/Pinnacle ERP.app")));
    }

    #[test]
    fn returns_none_outside_a_bundle() {
        assert_eq!(bundle_root(Path::new("/usr/local/bin/pinnacle")), None);
    }

    #[test]
    fn flags_app_translocation() {
        let bundle = Path::new("/private/var/folders/k9/x/T/AppTranslocation/94AF/d/Pinnacle ERP.app");
        assert!(needs_move(bundle));
    }

    #[test]
    fn flags_mounted_disk_image() {
        assert!(needs_move(Path::new("/Volumes/Pinnacle ERP/Pinnacle ERP.app")));
    }

    #[test]
    fn accepts_applications_and_user_folders() {
        assert!(!needs_move(Path::new("/Applications/Pinnacle ERP.app")));
        assert!(!needs_move(Path::new("/Users/client/Applications/Pinnacle ERP.app")));
    }
}
