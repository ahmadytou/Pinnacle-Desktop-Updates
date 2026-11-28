# Pinnacle ERP — desktop app (macOS + Windows)

A Tauri v2 desktop wrapper for Pinnacle Technology's client ERPs. Each client opens
`https://<company-code>.pinnacletechnology.biz` (e.g. `cmccrm`, `albazzam`): the app asks for the company code once,
remembers it, and offers **Switch Company…** in the menu. Adding a client needs no new build.

- macOS universal `.dmg` (Intel + Apple Silicon) and Windows 10/11 installer (`-setup.exe`)
- Offline screen with retry when the ERP can't be reached
- Signed over-the-air updates for both platforms from GitHub Releases (free)
- ERP popups open in app windows that share the login, and downloads go to `~/Downloads`

| Doc | For |
|---|---|
| [docs/CLIENT-INSTALL.md](docs/CLIENT-INSTALL.md) | Clients: how to install (Roman Urdu / English) |
| [docs/RELEASING.md](docs/RELEASING.md) | You: signing key, GitHub setup, how to ship an update |

## Develop

```bash
npm install
npm run tauri dev
```

Code: `src/` is the loader/offline page (bundled). `src-tauri/src/` holds the window, menu, updater and downloads logic.
The remote ERP site has no access to Tauri APIs (`src-tauri/capabilities/default.json`).
