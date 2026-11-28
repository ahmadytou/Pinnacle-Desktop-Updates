import { getVersion } from "@tauri-apps/api/app";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { BASE_DOMAIN, companyUrl, loadCompany, normalizeCompanyCode, saveCompany } from "./company";

/** Known-good host used to tell "wrong company code" apart from "no internet". */
const REFERENCE_URL = `https://${BASE_DOMAIN}/`;
const PROBE_TIMEOUT_MS = 10_000;
/** Keep the animated splash up at least this long on launch, even on fast connections. */
const SPLASH_MIN_MS = 2200;
/** Matches the .stage exit transition in styles.css. */
const EXIT_MS = 450;
/** After the launch animation, status changes (e.g. "Change company") show without the intro delay. */
const INTRO_MS = 1800;
const APP_TITLE = "Pinnacle ERP";

type View = "connecting" | "setup" | "offline";

const views: Record<View, HTMLElement> = {
  connecting: document.getElementById("connecting") as HTMLElement,
  setup: document.getElementById("setup") as HTMLElement,
  offline: document.getElementById("offline") as HTMLElement,
};
const form = document.getElementById("company-form") as HTMLFormElement;
const codeInput = document.getElementById("company-code") as HTMLInputElement;
const submitButton = document.getElementById("company-submit") as HTMLButtonElement;
const errorLabel = document.getElementById("company-error") as HTMLElement;
const retryButton = document.getElementById("retry") as HTMLButtonElement;
const changeCompanyButton = document.getElementById("change-company") as HTMLButtonElement;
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

function show(view: View): void {
  for (const [name, element] of Object.entries(views)) {
    element.hidden = name !== view;
  }
}

function setWindowTitle(code: string | null): void {
  const title = code ? `${APP_TITLE} — ${code.toUpperCase()}` : APP_TITLE;
  try {
    getCurrentWindow()
      .setTitle(title)
      .catch((error: unknown) => console.warn("could not set window title", error));
  } catch {
    document.title = title; // Outside the desktop app (e.g. a browser preview).
  }
}

/** Resolves true if the server answers at all (any HTTP status counts). */
async function isReachable(url: string): Promise<boolean> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), PROBE_TIMEOUT_MS);
  try {
    await fetch(url, { mode: "no-cors", cache: "no-store", signal: controller.signal });
    return true;
  } catch {
    return false;
  } finally {
    clearTimeout(timer);
  }
}

async function leaveFor(url: string): Promise<void> {
  document.body.classList.add("leaving");
  await delay(EXIT_MS);
  window.location.replace(url);
}

async function openCompany(code: string, minSplashMs = 0): Promise<void> {
  show("connecting");
  setWindowTitle(code);
  const [reachable] = await Promise.all([isReachable(companyUrl(code)), delay(minSplashMs)]);
  if (reachable) {
    await leaveFor(companyUrl(code));
    return;
  }
  show("offline");
}

function showSetup(prefill: string | null): void {
  setWindowTitle(null);
  show("setup");
  setError(null);
  codeInput.value = prefill ?? "";
  codeInput.focus();
  codeInput.select();
}

function setError(message: string | null): void {
  errorLabel.textContent = message ?? "";
  errorLabel.hidden = message === null;
  codeInput.setAttribute("aria-invalid", String(message !== null));
}

function setBusy(busy: boolean): void {
  submitButton.disabled = busy;
  codeInput.disabled = busy;
  submitButton.textContent = busy ? "Checking…" : "Continue";
}

async function submitCompany(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  const code = normalizeCompanyCode(codeInput.value);
  if (!code) {
    setError("Please enter a valid company code, e.g. cmccrm.");
    codeInput.focus();
    return;
  }

  setBusy(true);
  setError(null);
  const [companyFound, online] = await Promise.all([
    isReachable(companyUrl(code)),
    isReachable(REFERENCE_URL),
  ]);
  setBusy(false);

  if (companyFound) {
    saveCompany(code);
    setWindowTitle(code);
    await leaveFor(companyUrl(code));
    return;
  }
  setError(
    online
      ? `Company "${code}" not found. Please check the code.`
      : "No internet connection. Please check and try again.",
  );
  codeInput.focus();
}

function start(): void {
  document.querySelectorAll<HTMLElement>("[data-letters]").forEach(splitLetters);
  setTimeout(() => document.body.classList.remove("intro"), INTRO_MS);

  form.addEventListener("submit", (event) => void submitCompany(event));
  retryButton.addEventListener("click", () => {
    const code = loadCompany();
    if (code) void openCompany(code);
    else showSetup(null);
  });
  changeCompanyButton.addEventListener("click", () => showSetup(loadCompany()));
  window.addEventListener("online", () => {
    const code = loadCompany();
    if (!views.offline.hidden && code) void openCompany(code);
  });

  getVersion()
    .then((version) => (versionLabel.textContent = ` · v${version}`))
    .catch(() => undefined);

  const savedCode = loadCompany();
  const switching = new URLSearchParams(window.location.search).has("switch");
  if (savedCode && !switching) {
    void openCompany(savedCode, SPLASH_MIN_MS);
  } else {
    showSetup(savedCode);
  }
}

start();
