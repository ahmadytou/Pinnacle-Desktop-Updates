// Each client's ERP lives at https://<company-code>.pinnacletechnology.biz/.
// The app asks for the code once and remembers it on this computer.

export const BASE_DOMAIN = "pinnacletechnology.biz";

const STORAGE_KEY = "pinnacle.companyCode";
// A single DNS label: letters, digits and inner hyphens, at most 63 characters.
const CODE_PATTERN = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/;

/**
 * Turns what a user typed or pasted ("CMCCRM", "cmccrm.pinnacletechnology.biz",
 * "https://cmccrm.pinnacletechnology.biz/login") into a bare company code.
 * Returns null for anything that isn't a valid code, so no other website can be opened.
 */
export function normalizeCompanyCode(input: string): string | null {
  const suffix = `.${BASE_DOMAIN}`;
  const host = input
    .trim()
    .toLowerCase()
    .replace(/^[a-z][a-z0-9+.-]*:\/\//, "")
    .split(/[/?#]/)[0];
  const code = host.endsWith(suffix) ? host.slice(0, -suffix.length) : host;
  return CODE_PATTERN.test(code) ? code : null;
}

export function companyUrl(code: string): string {
  return `https://${code}.${BASE_DOMAIN}/`;
}

export function loadCompany(): string | null {
  try {
    return normalizeCompanyCode(localStorage.getItem(STORAGE_KEY) ?? "");
  } catch {
    return null;
  }
}

export function saveCompany(code: string): void {
  try {
    localStorage.setItem(STORAGE_KEY, code);
  } catch (error) {
    console.error("could not save company code", error);
  }
}
