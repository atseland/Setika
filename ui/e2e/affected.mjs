// Stier er relative til repoet. Ukjente endringer gir alltid minst røyktesten.
import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
const rules = [
  [/commands|autocomplete|komponist|mathfield/i, "autocomplete mattefelt input-language"],
  [/regress|regresjon|\/fit\.rs/i, "regresjon sheet"],
  [/sheet|table|spreadsheet/i, "sheet"],
  [/calculator|number|rounding|result\.rs/i, "cas numbers"],
  [/\/format\.rs$/, "cas numbers sheet probability"],
  [/space|3d/i, "space space-ticks conics"],
  [/settings|prefs|axisnames/i, "settings language error-language"],
  [/python/i, "python-ui python-runtime"],
  [/probability/i, "probability"],
  [/document|history|session|files/i, "files document-state tasks"],
  [/exam|shell|aboutdialog/i, "shell"],
  [/a11y|aria|styles|design\/.*css/i, "a11y a11y-axe"],
  [/casrow|cas_row|\/cas\.|\/cas\/|caspanel|cascontroller/i, "cas cas-rows pupil-ux"],
  [/selection|marking/i, "cas-merking"],
  [/geo\/src|tools|geometry/i, "cas-tools geometry-dynamics"],
  [/i18n|language/i, "language error-language"],
  [/graph|curve|draw/i, "graph-search"],
  [/generated\/|harness\.mjs|contract\.rs/i, "autocomplete"],
  [/^crates\/skolecas-(cas|expr|num)\//, "cas numbers"],
  [/^ui\/src\/(App|state|layout|components\/Workspace)\./, "app layout-ux"],
];
const git = (...args) =>
  execFileSync("git", args, { cwd: resolve(".."), encoding: "utf8" })
    .split("\0")
    .filter(Boolean);
const paths = process.argv.slice(2);
if (!paths.length)
  paths.push(
    ...git("diff", "--name-only", "-z", git("merge-base", "main", "HEAD")[0].trim()),
    ...git("ls-files", "--others", "--exclude-standard", "-z"),
  );
const files = new Set();
let smoke = false;
// Webappen (docs/webapp.md): det bare den bruker, og delte filer der den har egen kode.
const WEB_ONLY =
  /^crates\/skolecas-web\/|^ui\/src\/web\/|^ui\/scripts\/(serve|build)-web|^ui\/e2e\/web\.test/;
const WEB_TOO = /^ui\/src\/transport\.ts$|web_files\.rs$|^ui\/vite\.config/;
let web = false;
for (const path of paths) {
  if (path.startsWith("docs/") || path.startsWith("ui/unit/")) continue;
  if (WEB_ONLY.test(path) || WEB_TOO.test(path)) web = true;
  if (WEB_ONLY.test(path)) continue;
  if (/^ui\/e2e\/.+\.test\.mjs$/.test(path) && existsSync(resolve("..", path))) {
    files.add(path.slice(3));
    continue;
  }
  const matches = rules.filter(([re]) => re.test(path));
  if (!matches.length) console.warn("Mangler regel:", path);
  if (!matches.length || /commands|generated|contract|harness|^crates\//.test(path)) smoke = true;
  for (const [, names] of matches)
    for (const name of names.split(" ")) files.add("e2e/" + name + ".test.mjs");
}
if (smoke) console.log("pnpm -C ui smoke");
if (web) console.log("pnpm -C ui smoke:web && pnpm -C ui e2e:web e2e/web.test.mjs");
if (files.size)
  console.log("pnpm -C ui e2e:files", ...[...files].sort((a, b) => a.localeCompare(b)));
