// «Send tilbakemelding»: adressen appen åpner (ui/src/shared/feedback.ts) må være den skallet godtar
// (`FEEDBACK_URL` i src-tauri/src/lib.rs); ellers gir menypunktet stille `app.badLink`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { it } from "vitest";

const read = (rel) => readFileSync(new URL(rel, import.meta.url), "utf8");

it("appen åpner adressen skallet godtar", () => {
  const form = read("../src/shared/feedback.ts").match(/const FORM = "([^"]+)";/)?.[1];
  const app = read("../src/shared/feedback.ts").match(
    /FEEDBACK_APP_URL = `\$\{FORM\}([^`]*)`/,
  )?.[1];
  const rust = read("../../src-tauri/src/lib.rs").match(
    /const FEEDBACK_URL: &str = "([^"]+)";/,
  )?.[1];
  assert.ok(form && app !== undefined && rust, "fant adressene");
  assert.equal(`${form}${app}`, rust);
});
