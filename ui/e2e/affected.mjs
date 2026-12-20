// Stier er relative til repoet. Reglene ligger i affected-rules.mjs (enhetstesten sjekker dem). Ukjente endringer gir alltid minst røyktesten.
import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { appRun, RUST_ONLY, testsFor } from "./affected-rules.mjs";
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
  /^crates\/setika-web\/|^ui\/src\/web\/|^ui\/src\/shared\/seb\.ts$|^ui\/scripts\/(serve|build)-web|^ui\/e2e\/(web(-lagring|-pyodide|-domene)?|a11y-web)\.test|^ui\/scripts\/check-offsite/;
const WEB_TOO =
  /^ui\/src\/components\/app\/(TabRecoveryDialog|ExamProfile)\.tsx$|^ui\/src\/backend\/transport\.ts$|web_files\.rs$|^ui\/vite\.config/;
let web = false;
for (const path of paths) {
  // `ui/e2e-ekte/` kjøres for hånd (`pnpm e2e:ekte`, `wkwebview/`), `ui/e2e-app/` av `appRun` under,
  // og Rust-testene av `cargo nextest`.
  if (
    /^(docs|ui\/unit|ui\/e2e-ekte|ui\/e2e-app|kjoring)\/|^ui\/e2e\/affected/.test(path) ||
    RUST_ONLY.test(path)
  )
    continue;
  if (WEB_ONLY.test(path) || WEB_TOO.test(path)) web = true;
  if (WEB_ONLY.test(path)) continue;
  if (/^ui\/e2e\/.+\.test\.mjs$/.test(path) && existsSync(resolve("..", path))) {
    files.add(path.slice(3));
    continue;
  }
  const names = testsFor(path);
  const app = appRun([path]).length > 0;
  if (!names.length && !app) console.warn("Mangler regel:", path);
  if ((!names.length && !app) || /commands|generated|contract|harness|^crates\//.test(path))
    smoke = true;
  for (const name of names) files.add("e2e/" + name + ".test.mjs");
}
if (smoke) console.log("pnpm -C ui smoke");
// Den ekte appen (ui/e2e-app/): skallet, 3D og alt ui/e2e-app/ leser av svar og meldinger.
for (const line of appRun(paths)) console.log(line);
if (web)
  console.log(
    "pnpm -C ui smoke:web && pnpm -C ui e2e:web e2e/web.test.mjs e2e/web-lagring.test.mjs e2e/web-pyodide.test.mjs e2e/web-profil.test.mjs e2e/web-domene.test.mjs e2e/a11y-web.test.mjs e2e/web-tao.test.mjs",
  );
if (files.size)
  console.log("pnpm -C ui e2e:files", ...[...files].sort((a, b) => a.localeCompare(b)));
