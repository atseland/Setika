import { readFileSync } from "node:fs";

// Eksamensmodus finnes bare i appen (D351); webappen har eksamensprofilen (`web-profil.test.mjs`).
// Testene som går gjennom «Start eksamensmodus», hoppes over i webmodus og når EXAM_MODE_ENABLED er false.

/** Leser flagget fra den genererte kontrakten, og kaster hvis det ikke finnes. */
function examModeEnabled() {
  const source = readFileSync(new URL("../src/generated/contract.ts", import.meta.url), "utf8");
  const found = /^export const EXAM_MODE_ENABLED = (true|false);$/m.exec(source);
  if (!found) throw new Error("fant ikke EXAM_MODE_ENABLED i ui/src/generated/contract.ts");
  return found[1] === "true";
}

export const EXAM_SKIP = process.env.E2E_WEB
  ? "eksamensmodus finnes bare i appen; webappen har eksamensprofilen (web-profil.test.mjs)"
  : examModeEnabled()
    ? false
    : "eksamensmodus er av; se EXAM_MODE_ENABLED";
