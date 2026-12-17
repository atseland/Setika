// Testmappen på hermes før `rsync --delete` (ui/e2e-app/linux/mappe.sh, rettingsrunden F1).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, it } from "vitest";

const script = new URL("../e2e-app/linux/mappe.sh", import.meta.url).pathname;
const dir = ".local/share/setika-linux-test/repo";

/** Kjør skriptet med `home` som hjemmemappe. */
const check = (home, rel = dir) =>
  spawnSync("sh", ["-s", "--", rel], {
    input: readFileSync(script),
    env: { ...process.env, HOME: home },
  }).status;

describe("testmappen på hermes", () => {
  it("lager mappen under hjemmemappen", () => {
    const home = mkdtempSync(join(tmpdir(), "mappe-"));
    assert.equal(check(home), 0);
    assert.ok(existsSync(join(home, dir)));
    assert.equal(check(home), 0, "også når den finnes");
  });

  it("avviser en symbolsk lenke i stien, også på selve mappen, uten å røre målet", () => {
    for (const at of [".local/share", dir]) {
      const home = mkdtempSync(join(tmpdir(), "mappe-"));
      const outside = mkdtempSync(join(tmpdir(), "utenfor-"));
      writeFileSync(join(outside, "viktig.txt"), "x");
      const parent = join(home, at, "..");
      mkdirSync(parent, { recursive: true });
      symlinkSync(outside, join(home, at));
      assert.equal(check(home), 3, at);
      assert.ok(existsSync(join(outside, "viktig.txt")));
    }
  });

  it("avviser en sti som går ut av hjemmemappen", () => {
    const home = mkdtempSync(join(tmpdir(), "mappe-"));
    assert.equal(check(home, "../annen"), 3);
    assert.equal(check(home, "/tmp/annen"), 3);
    assert.equal(check(home, ""), 3);
  });

  it("kjor.sh sjekker mappen før den speiler med sletting", () => {
    const run = readFileSync(new URL("../e2e-app/linux/kjor.sh", import.meta.url), "utf8");
    const checked = run.indexOf("linux/mappe.sh");
    assert.ok(checked > 0 && checked < run.indexOf("rsync -a --delete"));
  });
});
