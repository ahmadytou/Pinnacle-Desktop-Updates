# Releasing a Pinnacle ERP update (OTA)

Installed apps check `https://github.com/ahmadytou/Pinnacle-Desktop-Updates/releases/latest/download/latest.json` on every launch
(and via **Pinnacle ERP → Check for Updates…**). Publishing a new GitHub Release updates every client. Hosting is free.

## The signing key (very important)

| File | What it is |
|---|---|
| `~/.tauri/pinnacle-erp.key` | **Private** updater signing key. Never commit or share it. |
| `~/.tauri/pinnacle-erp.key.password` | Its password. |
| `~/.tauri/pinnacle-erp.key.pub` | Public key (already in `src-tauri/tauri.conf.json`). |

**If you lose the private key or its password, installed apps can never be updated again.** Every client would have to
download a new `.dmg` by hand. Back both files up now (password manager, encrypted USB). They are not inside the project
folder, and `.gitignore` blocks `*.key` just in case.

## One-time GitHub setup

1. Create a **public** repo (free Releases downloads need no login on a public repo). Only the app shell lives here, no ERP data.
2. The updater URL in `src-tauri/tauri.conf.json` → `plugins.updater.endpoints` already points at this repo.
3. Repo → **Settings → Secrets and variables → Actions → New repository secret**:
   - `TAURI_SIGNING_PRIVATE_KEY` = the full contents of `~/.tauri/pinnacle-erp.key`
     (`pbcopy < ~/.tauri/pinnacle-erp.key` copies it)
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` = the contents of `~/.tauri/pinnacle-erp.key.password`
4. Push the project:
   ```bash
   git init && git add . && git commit -m "Pinnacle ERP desktop app" && git branch -M main
   git remote add origin https://github.com/ahmadytou/Pinnacle-Desktop-Updates.git && git push -u origin main
   ```

## Every release

1. Bump `"version"` in `src-tauri/tauri.conf.json` (e.g. `1.0.0` → `1.0.1`). Clients only update to a **higher** version.
2. Commit, tag with the same version, and push:
   ```bash
   git commit -am "release 1.0.1" && git tag v1.0.1 && git push && git push origin v1.0.1
   ```
3. GitHub Actions (`.github/workflows/release.yml`) builds the Mac universal `.dmg` and then the Windows `-setup.exe`, with
   signed updater bundles and one `latest.json` covering both. The release stays a draft until both are uploaded, then it is
   published (about 25 min, **Actions** tab). Mac and Windows clients get the prompt on their next launch.

Every push to `main` also runs `.github/workflows/ci.yml`, which builds both installers **without** releasing them.
Download them from the run's **Artifacts** section to try a build before tagging.

To add release notes that clients see in the update dialog, edit the release body on GitHub after it's published.
`latest.json`'s `notes` field comes from `releaseBody` in the workflow.

## Build locally (optional)

```bash
export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/pinnacle-erp.key)"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$(cat ~/.tauri/pinnacle-erp.key.password)"
npm run tauri build -- --target universal-apple-darwin
```

Output: `src-tauri/target/universal-apple-darwin/release/bundle/dmg/Pinnacle ERP_<version>_universal.dmg`.

## Why clients see a warning on first launch (unsigned app)

The app is ad-hoc signed only, because Apple's Developer ID signing + notarization costs **$99/year** (Apple Developer
Program). Without it, macOS blocks the first launch and clients must approve it once (see `docs/CLIENT-INSTALL.md`).
Updates installed by the app itself are **not** blocked.

To remove the warning entirely: join the Apple Developer Program, then set `bundle.macOS.signingIdentity` to your
"Developer ID Application" certificate and add `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID`,
`APPLE_PASSWORD` (app-specific password) and `APPLE_TEAM_ID` as Actions secrets/env for `tauri-action`. Tauri then signs
and notarizes automatically.

**Windows** shows "Windows protected your PC" (SmartScreen) on first install because the installer isn't code-signed.
Clients click **More info → Run anyway** once. Updates downloaded by the app itself don't trigger it. To remove the warning,
sign the installer: Microsoft Azure Artifact Signing (roughly $10/month) or an OV/EV code-signing certificate (roughly
$200–400/year), configured under `bundle.windows` in `src-tauri/tauri.windows.conf.json`.
