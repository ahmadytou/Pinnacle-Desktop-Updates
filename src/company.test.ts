// Run with: npm test  (Node's built-in test runner; no extra dependencies)
import { test } from "node:test";
import assert from "node:assert/strict";

import { companyUrl, normalizeCompanyCode } from "./company.ts";

test("accepts a plain company code", () => {
  assert.equal(normalizeCompanyCode("cmccrm"), "cmccrm");
});

test("ignores case and surrounding spaces", () => {
  assert.equal(normalizeCompanyCode("  AlBazzam "), "albazzam");
});

test("accepts the full host or a pasted URL", () => {
  assert.equal(normalizeCompanyCode("cmccrm.pinnacletechnology.biz"), "cmccrm");
  assert.equal(normalizeCompanyCode("https://cmccrm.pinnacletechnology.biz/login?x=1"), "cmccrm");
});

test("allows inner hyphens and digits", () => {
  assert.equal(normalizeCompanyCode("abc-2"), "abc-2");
});

test("rejects empty or malformed codes", () => {
  for (const bad of ["", "   ", "-abc", "abc-", "ab_c", "a b", "a".repeat(64)]) {
    assert.equal(normalizeCompanyCode(bad), null, bad);
  }
});

test("rejects other websites and nested hosts", () => {
  for (const bad of ["evil.com", "https://evil.com", "x.cmccrm", "cmccrm.pinnacletechnology.biz.evil.com"]) {
    assert.equal(normalizeCompanyCode(bad), null, bad);
  }
});

test("builds the company URL", () => {
  assert.equal(companyUrl("cmccrm"), "https://cmccrm.pinnacletechnology.biz/");
});
