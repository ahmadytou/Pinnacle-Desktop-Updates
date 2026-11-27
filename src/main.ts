import { getVersion } from "@tauri-apps/api/app";

const ERP_URL = "https://cmc.pinnacletechnology.biz/";
const PROBE_TIMEOUT_MS = 10_000;

const connecting = document.getElementById("connecting") as HTMLElement;
const offline = document.getElementById("offline") as HTMLElement;
const retry = document.getElementById("retry") as HTMLButtonElement;
const versionLabel = document.getElementById("version") as HTMLElement;

function show(state: "connecting" | "offline"): void {
  connecting.hidden = state !== "connecting";
  offline.hidden = state !== "offline";
}

/** Resolves true if the ERP server answers at all (any HTTP status counts). */
async function isReachable(): Promise<boolean> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), PROBE_TIMEOUT_MS);
  try {
    await fetch(ERP_URL, { mode: "no-cors", cache: "no-store", signal: controller.signal });
    return true;
  } catch {
    return false;
  } finally {
    clearTimeout(timer);
  }
}

async function connect(): Promise<void> {
  show("connecting");
  if (await isReachable()) {
    window.location.replace(ERP_URL);
    return;
  }
  show("offline");
}

retry.addEventListener("click", () => void connect());
window.addEventListener("online", () => {
  if (!offline.hidden) void connect();
});

getVersion()
  .then((version) => (versionLabel.textContent = ` · v${version}`))
  .catch(() => undefined);

void connect();
