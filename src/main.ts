import { getVersion } from "@tauri-apps/api/app";

const ERP_URL = "https://cmc.pinnacletechnology.biz/";
const PROBE_TIMEOUT_MS = 10_000;
/** Keep the animated splash up at least this long on launch, even on fast connections. */
const SPLASH_MIN_MS = 2200;
/** Matches the .stage exit transition in styles.css. */
const EXIT_MS = 450;

const connecting = document.getElementById("connecting") as HTMLElement;
const offline = document.getElementById("offline") as HTMLElement;
const retry = document.getElementById("retry") as HTMLButtonElement;
const versionLabel = document.getElementById("version") as HTMLElement;

const delay = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/** Wraps each character in a span with its index so CSS can stagger the reveal. */
function splitLetters(element: HTMLElement): void {
  const text = element.textContent ?? "";
  element.setAttribute("aria-label", text);
  const spans = [...text].map((char, index) => {
    const span = document.createElement("span");
    span.textContent = char === " " ? " " : char;
    span.style.setProperty("--i", String(index));
    span.setAttribute("aria-hidden", "true");
    return span;
  });
  element.replaceChildren(...spans);
}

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

async function connect(minSplashMs = 0): Promise<void> {
  show("connecting");
  const [reachable] = await Promise.all([isReachable(), delay(minSplashMs)]);
  if (!reachable) {
    show("offline");
    return;
  }
  document.body.classList.add("leaving");
  await delay(EXIT_MS);
  window.location.replace(ERP_URL);
}

document.querySelectorAll<HTMLElement>("[data-letters]").forEach(splitLetters);

retry.addEventListener("click", () => void connect());
window.addEventListener("online", () => {
  if (!offline.hidden) void connect();
});

getVersion()
  .then((version) => (versionLabel.textContent = ` · v${version}`))
  .catch(() => undefined);

void connect(SPLASH_MIN_MS);
