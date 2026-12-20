// T7-prøven (docs/tao.md): felles for skriptene som går mot TAO på https://community.tao.internal.
// Chromium når TAO på 127.0.0.1 (qti/tao/tao.sh) og godtar TAOs selvsignerte sertifikat.
// Profiler og skjermbilder havner i UT (standard: $TMPDIR/setika-t7), aldri i repoet.
import { mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "../../ui/node_modules/playwright-core/index.mjs";

export const UT = process.env.UT ?? join(tmpdir(), "setika-t7");
mkdirSync(UT, { recursive: true });
export const ut = (navn) => join(UT, navn);

export async function open(profil = "tao-profil") {
  const ctx = await chromium.launchPersistentContext(ut(profil), {
    ignoreHTTPSErrors: true,
    viewport: { width: 1400, height: 900 },
    // --ignore-certificate-errors: ellers nekter Chromium TAOs service worker på det selvsignerte sertifikatet.
    args: ["--host-resolver-rules=MAP community.tao.internal 127.0.0.1", "--ignore-certificate-errors"],
  });
  const page = ctx.pages()[0] ?? (await ctx.newPage());
  return { ctx, page };
}

/** Logg inn i TAO-portalen (standardbrukerne fra TAO CE) og avvis informasjonskapslene. */
export async function login(page, user = "admin", pass = "password") {
  await page.goto("https://community.tao.internal/portal/");
  await page.waitForTimeout(2500);
  if (page.url().includes("login")) {
    await page.getByRole("textbox", { name: "Username" }).fill(user);
    await page.locator("input[name=password]").fill(pass);
    await page.getByRole("button", { name: /log in/i }).click();
    await page.waitForTimeout(5000);
  }
  const rej = page.getByRole("button", { name: /reject all/i });
  if (await rej.count()) await rej.first().click().catch(() => {});
}

/** Backoffice (klassisk TAO) åpnes via innholdsbanken, som logger inn der. */
export async function backoffice(page, href) {
  await page.goto("https://community.tao.internal/portal/content-bank");
  await page.waitForURL(/backoffice/, { timeout: 30000 });
  await page.waitForTimeout(3000);
  if (href) {
    await page.goto(href);
    await page.waitForTimeout(5000);
  }
}
