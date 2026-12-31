// Layout, navigasjon og verktøy: topplinjen, veiledningen i grafikkfeltet, skjermtastaturet,
// meldinger og menyer.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { coordinates, GL, near, start, WEB } from "./harness.mjs";

let t;

describe("Layout og navigasjon", () => {
  before(async () => (t = await start({ args: GL })), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const size = async (width, height) => {
    await t.page.setViewportSize({ width, height });
    await t.idle();
  };
  const menu = async (item) => {
    await t.press(t.page.getByRole("button", { name: /^Arkiv:/ }));
    await t.press(t.page.getByRole("menuitem", { name: item, exact: true }));
  };
  const input = () => t.field();
  const keyboard = () => t.page.getByRole("region", { name: "Matematisk tastatur" });

  /** Det som ligger oppå hverandre, stikker utenfor eller ikke kan treffes i topplinjen. */
  const topbarProblems = () =>
    t.page.evaluate(() => {
      const found = [];
      const name = (e) => e.textContent.trim() || e.getAttribute("aria-label") || e.tagName;
      const parts = [
        ...document.querySelectorAll(".topbar-left > *, .apps [role=tab], .topbar-actions > *"),
      ];
      const boxes = parts.map((e) => [e, e.getBoundingClientRect()]);
      boxes.forEach(([a, p], i) => {
        if (p.left < -0.5 || p.right > document.documentElement.clientWidth + 0.5)
          found.push(`${name(a)} stikker utenfor`);
        for (const [b, q] of boxes.slice(i + 1)) {
          const across = Math.min(p.right, q.right) - Math.max(p.left, q.left);
          const down = Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top);
          if (across > 0.5 && down > 0.5) found.push(`${name(a)} ligger over ${name(b)}`);
        }
        if (a.tagName === "BUTTON") {
          const hit = document.elementFromPoint(p.left + p.width / 2, p.top + p.height / 2);
          if (!a.contains(hit)) found.push(`${name(a)} kan ikke treffes`);
          if (a.scrollWidth > a.clientWidth + 1) found.push(`${name(a)} er klippet`);
        }
      });
      const apps = document.querySelector(".apps");
      if (apps.scrollWidth > apps.clientWidth + 1) found.push("app-velgeren må rulles");
      return found;
    });

  it("har en topplinje uten overlapp i smale og brede vinduer, på alle språk", async () => {
    // Et langt filnavn er det trangeste tilfellet.
    await t.eval("a = 1");
    await t.rpc("test_set_dialog_path", {
      name: "en ganske lang oppgave om andregradsfunksjoner.setika",
    });
    await t.page.keyboard.press("Control+s");
    if (WEB) {
      // Nedlastingen gir ikke navnet tilbake til dokumentet; filen åpnes igjen for å få det i tittelen.
      await t.page
        .getByRole("status")
        .getByText(/^Lagret «/)
        .waitFor();
      await menu("Åpne …");
    }
    await t.until(async () => /andregrads/.test(await t.page.title()), "lagringen");
    for (const language of ["nb", "nn", "en"]) {
      await size(1440, 900);
      await t.language(language);
      for (const width of [
        720, 761, 800, 900, 1000, 1024, 1100, 1139, 1140, 1200, 1239, 1240, 1280, 1440,
      ]) {
        await size(width, width < 1000 ? 600 : 800);
        assert.deepEqual(await topbarProblems(), [], `${language}, ${width} px`);
      }
    }
    await t.language("nb");
    // Toppfeltet velger form etter hvor mye plass innholdet faktisk får (normal, smal, kompakt, brutt), ikke
    // etter vindusbredden. Harnessen zoomer med CSS-zoom på roten; layoutbredden blir da vindu / zoom,
    // som i appen (webview-zoom), og det er den toppfeltet måler. Med seks faner (uten Graf og
    // Geometri) får de plass på én linje også ved 720 px, så her sjekkes bare at ingenting overlapper.
    await size(720, 600);
    assert.deepEqual(await topbarProblems(), [], "720 × 600");
    const oneLine = () =>
      t.until(
        () =>
          t.page
            .locator(".topbar")
            .evaluate(
              (e) =>
                e.getBoundingClientRect().height /
                  (Number(document.documentElement.style.zoom) || 1) <
                70,
            ),
        "ett linjes toppfelt",
      );
    const view = async (largeScreen, fontSize) => {
      await t.rpc("set_app_settings", {
        settings: { ...(await t.rpc("app_settings")), largeScreen, fontSize },
      });
      await t.reload();
    };
    // Normal, Storskjerm (zoom 1,29: layoutbredde 1120 og 996) og Storskjerm + Stor tekst (zoom 1,57: 917 og 815).
    /** @type {[boolean, number, number[]][]} */
    const views = [
      [false, 14, [1440, 1280]],
      [true, 14, [1440, 1280]],
      [true, 18, [1440, 1280]],
    ];
    for (const [largeScreen, fontSize, widths] of views) {
      await view(largeScreen, fontSize);
      for (const width of widths) {
        await size(width, 800);
        await oneLine();
        assert.deepEqual(
          await topbarProblems(),
          [],
          `${width}, Storskjerm ${largeScreen}, tekst ${fontSize}`,
        );
        assert.equal(await t.tabs().getByRole("tab").count(), 6, "alle faner er der");
      }
    }
    await view(false, 14);
    await size(1440, 900);
    await size(800, 600);
    await t.app("Kalkulator");
    await t.page.getByRole("combobox", { name: "Regnestykke" }).waitFor();
  });

  // Smal skjerm (D405): grafikken øverst, så radene, og feltet nederst med siste rad rett over.
  describe("smal skjerm", () => {
    const boxes = () =>
      t.page.evaluate(() => {
        const box = (selector) => {
          const e = document.querySelector(selector);
          const r = e?.getBoundingClientRect();
          return r && r.height > 0
            ? { top: r.top, bottom: r.bottom, left: r.left, right: r.right }
            : undefined;
        };
        return {
          graph: box(".panel-graphics canvas"),
          log: box(".cas-rows"),
          last: box(".cas-row:last-child"),
          composer: box(".komponist"),
          keyboard: box(".keyboard"),
          topbar: box(".topbar"),
          page: document.documentElement.scrollHeight - window.innerHeight,
        };
      });
    const toggle = () =>
      t.press(t.page.locator(".komponist").getByRole("button", { name: "Matematisk tastatur" }));
    const rows = async () => {
      for (const row of ["f(x) := x^2 - 2", "f(3)", "2 + 3", "Løs(f(x) = 7)", "g(x) := x + 1"])
        await t.casType(row);
      await t.idle();
    };
    /** Siste rad er hel og står inntil feltet. */
    const lastAtField = ({ last, composer }) => {
      const gap = composer.top - last.bottom;
      assert.ok(gap >= -1 && gap <= 12, `${gap} px mellom siste rad og feltet`);
    };

    it("har hele bredden til besvarelsen på telefon, også figuren", async () => {
      await size(390, 664);
      await t.typeAll("f(x) := x^2 - 2");
      await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
      const paper = t.page.locator(".answer-paper");
      await paper.locator(".d-figure svg").waitFor();
      const found = await paper.evaluate((e) => ({
        width: e.clientWidth,
        over: e.scrollWidth - e.clientWidth,
        under: e.getBoundingClientRect().top,
        side: document.querySelector(".delivery-side").getBoundingClientRect().bottom,
      }));
      assert.ok(found.width >= 340 && found.over <= 0, JSON.stringify(found));
      assert.ok(found.under >= found.side, "arket står under valgene");
      await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    });

    it("har grafikken øverst og feltet nederst på telefon, og tastaturet under feltet", async () => {
      await size(390, 844);
      await t.casType("1/2 + 1/3");
      await t.idle();
      lastAtField(await boxes());
      await rows();
      const before = await boxes();
      assert.ok(before.graph.bottom <= before.log.top, "grafikken står over radene");
      lastAtField(before);
      assert.ok(Math.abs(before.composer.bottom - 844) <= 1, "feltet står nederst");
      assert.ok(before.page <= 0, "siden ruller ikke");
      assert.ok(before.topbar.bottom <= 100, "toppfeltet har to linjer");
      assert.deepEqual(await topbarProblems(), []);

      await toggle();
      await keyboard().waitFor();
      await t.idle();
      const open = await boxes();
      assert.equal(open.graph, undefined, "grafikken viker for tastaturet");
      assert.ok(open.composer.bottom <= open.keyboard.top + 1, "tastaturet står under feltet");
      assert.ok(Math.abs(open.keyboard.bottom - 844) <= 1, "hele tastaturet er synlig");
      lastAtField(open);

      // En graf laget mens grafikken er skjult, er der når tastaturet lukkes.
      await t.casType("h(x) := 2x");
      await t.idle();
      lastAtField(await boxes());
      await toggle();
      await keyboard().waitFor({ state: "detached" });
      await t.idle();
      const after = await boxes();
      assert.deepEqual(after.graph, before.graph, "grafikken er tilbake på samme plass");
      lastAtField(after);
    });

    it("lukker tastaturet når et verktøy trenger grafikken", async () => {
      await size(390, 844);
      await toggle();
      await keyboard().waitFor();
      await t.tool("Punkt");
      await keyboard().waitFor({ state: "detached" });
      await t.idle();
      assert.ok((await boxes()).graph, "grafikken er framme");
    });

    it("lukker tastaturet når Skjæring venter på et valg i grafikken", async () => {
      await size(390, 844);
      await t.casType("f(x) := x^2 - 4");
      await toggle();
      await keyboard().waitFor();
      await t.press(t.page.getByRole("button", { name: "Flere varianter for Graf", exact: true }));
      await t.page.getByRole("menuitem", { name: "Skjæring", exact: true }).click();
      await keyboard().waitFor({ state: "detached" });
      await t.idle();
      assert.ok((await boxes()).graph, "grafikken er framme");
    });

    it("har siste rad, hele feltet og hele tastaturet framme når vinduet krymper", async () => {
      await size(390, 844);
      await toggle();
      const panel = () => t.page.locator(".panel-cas").boundingBox();
      const whole = async (tab) => {
        await keyboard().getByRole("tab", { name: tab, exact: true }).click();
        await t.idle();
        const { composer, keyboard: keys } = await boxes();
        const { y, height } = await panel();
        assert.ok(composer.top >= y && composer.bottom <= keys.top + 1, `${tab}: feltet er fritt`);
        assert.ok(keys.bottom <= y + height + 1, `${tab}: tastaturet er helt innenfor panelet`);
      };
      // Tom logg: eksemplene viker for tastaturet.
      for (const height of [664, 390]) {
        await size(height === 390 ? 320 : 390, height);
        for (const tab of ["ABC", "f(x)"]) await whole(tab);
      }
      await size(390, 844);
      await rows();
      for (const [width, height] of [
        [390, 664],
        [375, 553],
        [320, 390],
      ]) {
        await size(width, height);
        for (const tab of ["ABC", "f(x)"]) await whole(tab);
        lastAtField(await boxes());
      }
    });

    it("lar lista stå når eleven har rullet opp", async () => {
      await size(390, 844);
      await rows();
      const log = t.page.locator(".cas-rows");
      await log.evaluate((e) => (e.scrollTop = 0));
      await t.idle();
      await toggle();
      await keyboard().waitFor();
      await t.idle();
      assert.equal(await log.evaluate((e) => e.scrollTop), 0);
    });

    it("klipper ikke et kort svar ved siden av «Definisjon» i det smaleste vinduet", async () => {
      await size(320, 640);
      await t.casType("f(x) := x^3 - 3x");
      await t.idle();
      const line = t.page.locator(".cas-row .svar").first();
      assert.equal(await line.locator(".clip").getAttribute("data-more"), "false");
      const [tag, form] = [
        await line.locator(".cas-tag").boundingBox(),
        await line.locator(".cas-form").boundingBox(),
      ];
      assert.ok(tag.x + tag.width <= form.x, "merket står til venstre for svarformknappen");
      assert.ok(Math.abs(tag.y + tag.height / 2 - form.y - form.height / 2) <= 2, "på samme linje");
    });

    it("viser grafikken, radene og tastaturet samtidig på nettbrett på høykant", async () => {
      await size(820, 1180);
      await rows();
      await toggle();
      await keyboard().waitFor();
      await t.idle();
      const { graph, log, composer, keyboard: keys, ...rest } = await boxes();
      assert.ok(graph.bottom - graph.top > 250, "grafikken er fortsatt brukbar");
      assert.ok(graph.bottom <= log.top && composer.bottom <= keys.top + 1, "ingenting dekkes");
      assert.ok(Math.abs(keys.bottom - 1180) <= 1);
      lastAtField({ composer, ...rest });
    });

    it("står side om side i et liggende vindu", async () => {
      await size(800, 600);
      await t.casType("2 + 3");
      const { graph, log } = await boxes();
      assert.ok(log.right <= graph.left + 1, "radene står til venstre for grafikken");
      assert.ok(graph.bottom - graph.top > 400, "grafikken får hele høyden");
    });

    it("står side om side med telefonen på tvers", async () => {
      await size(844, 390);
      await rows();
      const { graph, log, composer, page } = await boxes();
      assert.ok(log.right <= graph.left + 1, "radene står til venstre for grafikken");
      assert.ok(composer.bottom <= 391 && page <= 0, "feltet er synlig uten rulling");
      await toggle();
      await keyboard().waitFor();
      const keys = await keyboard().boundingBox();
      const area = await t.page.locator(".panel-graphics").boundingBox();
      assert.ok(keys.y >= area.y - 1 && keys.y + keys.height <= 391, "hele tastaturet er synlig");
    });
  });

  it("viser hjelpepillen for valgt verktøy i grafikkfeltet", async () => {
    for (const [width, height] of [
      [800, 600],
      [1280, 800],
    ]) {
      await size(width, height);
      await t.show("Verktøy");
      // Området for opplesing står klart før verktøyet velges.
      const region = t.page.locator(".graphics .tool-guide [role=status]");
      // I CAS står verktøyene framme hele tiden, så Mangekant er fortsatt valgt i andre runde.
      if (width === 800) {
        assert.equal(await region.innerText(), "");
        await t.tool("Mangekant");
      }
      assert.match(await region.innerText(), /Mangekant[^]*Klikk hjørnene/);
      const guide = t.page.locator(".graphics .tool-guide");
      await guide.getByText("Klikk hjørnene og avslutt på det første.").waitFor();
      // I et lavt vindu kan arbeidsflaten rulles.
      await guide.scrollIntoViewIfNeeded();
      const [box, field] = [
        await guide.boundingBox(),
        await t.page.locator(".graphics").boundingBox(),
      ];
      assert.ok(
        box.x >= field.x && box.y >= field.y && box.x + box.width <= field.x + field.width + 0.5,
        `veiledningen stikker ut av grafikkfeltet: ${JSON.stringify({ box, field })}`,
      );
      assert.ok(box.y + box.height <= height, "veiledningen er under vinduskanten");
      // Teksten står ett sted.
      assert.equal(await t.page.getByText("Klikk hjørnene og avslutt på det første.").count(), 1);
    }
    await t.press(t.page.locator(".tool-guide").getByRole("button", { name: "Avbryt" }));
    await t.page.locator(".tool-guide-picked").waitFor({ state: "detached" });
    await t.page.getByRole("button", { name: "Flytt", exact: true, pressed: true }).waitFor();
  });

  it("sier i hjelpepillen hva som er valgt og hva som er neste steg", async () => {
    await size(1280, 800);
    await t.show("Verktøy");
    await t.tool("Punkt");
    await t.click(0, 0);
    await t.click(3, 2);
    await t.tool("Linje");
    const region = t.page.locator(".graphics .tool-guide [role=status]");
    assert.equal(await region.getAttribute("aria-live"), "polite");
    // Før første klikk: den vanlige instruksen.
    assert.match(await region.innerText(), /Klikk to punkter/);
    await t.click(0, 0);
    await region.getByText("A er valgt. Velg ett punkt til.").waitFor();
    assert.equal(await t.page.getByText("Klikk to punkter.").count(), 0);
    if (process.env.PILL_SHOT)
      await t.page.locator(".graphics").screenshot({ path: process.env.PILL_SHOT });
    await t.click(3, 2);
    await t.page.locator(".tool-guide-picked").waitFor({ state: "detached" });
    // Verktøyet er ferdig og venter på et nytt par: instruksen er tilbake.
    await region.getByText("Klikk to punkter.").waitFor();
  });

  it("viser på CAS-raden i 3D at et skrevet objekt vises", async () => {
    // Før: synlighetsprikken på raden i Utforsk (3D). Nå eier CAS-raden objektet, og øyet viser det.
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
    await t.show("CAS");
    await t.casType("P = (1, 2, 3)");
    const eye = t.casEye(1);
    await t.until(async () => (await eye.getAttribute("aria-pressed")) === "true", "at P vises");
    assert.equal((await t.named("P")).kind, "point3");
  });

  it("viser objektets egen farge i feltet for egendefinert farge", async () => {
    await t.typeAll("f(x) = x", "g(x) = x + 1", "h(x) = x + 2");
    const { color } = (await t.named("h")) ?? {};
    const box = await t.casProperties("h(x) = x + 2");
    await t.press(box.getByRole("tab", { name: "Utseende" }));
    const chosen = await box.locator("input[name=color]:checked").getAttribute("value");
    assert.notEqual(chosen, "--obj-1", String(color));
    const expected = await t.page.evaluate(
      (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim(),
      chosen,
    );
    assert.equal(await box.locator("input[type=color]").inputValue(), expected);
  });

  it("lar hjelpepillen ligge over tegneflaten uten å flytte den, også når grafikkfeltet er smalt", async () => {
    const guide = t.page.locator(".graphics .tool-guide");
    const surface = () => t.canvas().boundingBox();
    await size(800, 600);
    await t.show("Verktøy");
    const whole = await surface();
    await t.tool("Mangekant");
    const chosen = await surface();
    // Pillen er et overlegg: figuren beholder størrelsen, og pillen holder seg inni kortet.
    assert.deepEqual([chosen.width, chosen.height], [whole.width, whole.height]);
    const [pill, card] = [
      await guide.boundingBox(),
      await t.page.locator(".graphics").boundingBox(),
    ];
    assert.ok(
      pill.x >= card.x && pill.x + pill.width <= card.x + card.width + 0.5,
      JSON.stringify({ pill, card }),
    );
    await t.click(-1, -1);
    // Til venstre for knappene i hjørnet.
    await t.click(1, -1);
    await guide.getByText("2 valgt").waitFor();
    // Framdriften flytter ikke figuren midt i en konstruksjon.
    const after = await surface();
    assert.deepEqual([after.width, after.height], [chosen.width, chosen.height]);
    for (const language of ["nb", "nn", "en"]) {
      await t.language(language);
      await t.idle();
      for (const [width, height] of [
        [800, 600],
        [800, 800],
        [1000, 700],
        [720, 480],
      ]) {
        await size(width, height);
        const canvas = await surface();
        assert.ok(canvas.width > 200 && canvas.height > 150, `${language}, ${width} × ${height}`);
        const [box, field] = [
          await guide.boundingBox(),
          await t.page.locator(".graphics").boundingBox(),
        ];
        assert.ok(box.x >= field.x - 0.5 && box.x + box.width <= field.x + field.width + 0.5);
        assert.ok(await guide.getByRole("button").isVisible());
      }
    }
    await t.language("nb");
    await size(800, 600);
    // Klikkene treffer der de siktes etter at veiledningen har fått sin plass.
    await t.click(0, 1);
    await t.click(-1, -1);
    const corners = await t.until(async () => {
      const points = (await t.objects()).filter((o) => o.kind === "point");
      return points.length === 3 && points;
    }, "mangekanten");
    const found = corners.map(coordinates);
    for (const [i, [x, y]] of [
      [-1, -1],
      [1, -1],
      [0, 1],
    ].entries()) {
      near(found[i][0], x, 0.05);
      near(found[i][1], y, 0.05);
    }
    // `E2E_SHOTS=<mappe>` tar bildet.
    const shots = process.env.E2E_SHOTS;
    if (shots) await t.page.screenshot({ path: join(shots, "veiledning-800.png") });
    // Med god plass ligger veiledningen i hjørnet, og feltet beholder hele flaten.
    await size(1680, 900);
    const wide = await surface();
    await t.press(guide.getByRole("button", { name: "Avbryt" }));
    assert.deepEqual(await surface(), wide);
  });

  it("åpner ikke skjermtastaturet av seg selv med mus og tastatur, og husker valget", async () => {
    await input().click();
    await t.idle();
    assert.equal(await keyboard().count(), 0);
    await t.page.keyboard.press("Shift+Tab");
    await t.page.keyboard.press("Tab");
    await t.idle();
    assert.equal(await keyboard().count(), 0);

    const toggle = () => t.page.getByRole("button", { name: "Matematisk tastatur", exact: true });
    await t.press(toggle());
    await keyboard().waitFor();
    // Valget om å ha det framme gjelder også neste gang: inntastingen har fokus ved oppstart
    // (E103), så tastaturet står framme med en gang.
    await t.reload();
    await keyboard().waitFor();
    await t.press(t.page.getByRole("button", { name: "Lukk tastaturet" }));
    await t.reload();
    await input().click();
    await t.idle();
    assert.equal(await keyboard().count(), 0);
  });

  /** Berøring av feltet, uten en berøringsskjerm i testen. */
  const touch = () =>
    input().evaluate((field) => {
      field.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch" }));
      field.focus();
      field.click();
    });

  it("åpner skjermtastaturet ved berøring til brukeren har lukket det", async () => {
    await touch();
    await keyboard().waitFor();
    await t.press(t.page.getByRole("button", { name: "Lukk tastaturet" }));
    await input().evaluate((field) => field.blur());
    await touch();
    await t.idle();
    assert.equal(await keyboard().count(), 0);
  });

  // Solid 2-grunnlaget (fase1-funn F6): Escape på en tast lukker tastaturet med første trykk, også
  // når fokus går tilbake til feltet (og `focusin` der) før valget er oppdatert.
  it("Escape på en tast i skjermtastaturet lukker det med én gang", async () => {
    await input().click();
    const toggle = t.page.getByRole("button", { name: "Matematisk tastatur", exact: true });
    await t.press(toggle);
    await keyboard().waitFor();
    await keyboard().getByRole("tab").first().focus();
    await t.page.keyboard.press("Escape");
    await t.idle();
    assert.equal(await keyboard().count(), 0, "tastaturet er lukket");
    // Mattefeltet tar fokus ca. 60 ms etter kallet.
    await t.until(
      () => input().evaluate((el) => el === document.activeElement),
      "fokus tilbake i feltet",
    );
  });

  // E48: krøllparentesene kommer i par fra én tast, ikke som løse `{` og `}` eleven kan tro er påkrevd.
  it("Liste-tasten setter inn en liste med plass til elementene", async () => {
    await input().click();
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
    await keyboard().waitFor();
    await t.press(keyboard().getByRole("tab", { name: "αβγ" }));
    assert.equal(await keyboard().getByRole("button", { name: "{", exact: true }).count(), 0);
    await t.press(keyboard().getByRole("tab", { name: "f(x)" }));
    await t.press(keyboard().getByRole("button", { name: "Liste", exact: true }));
    await t.page.keyboard.type("1,2,3");
    await t.page.keyboard.press("Enter");
    await t.until(async () => (await t.rpc("cas_rows")).length === 1, "raden er lagret");
    const [row] = await t.rpc("cas_rows");
    assert.equal(row.input.replace(/\s/g, ""), "{1,2,3}");
    assert.equal(row.error ?? null, null);
  });

  it("kvitterer for lagring", async () => {
    await t.type("a = 1");
    await t.rpc("test_set_dialog_path", { name: "kvittering.setika" });
    await menu("Lagre");
    // Nedlastingen gir ikke navnet tilbake til dokumentet, så webappen kvitterer med «Uten navn».
    await t.page
      .getByRole("status")
      .getByText(WEB ? /^Lagret «/ : "Lagret «kvittering».")
      .waitFor();
  });

  it("fjerner inntastingsfeilen når feltet endres", async () => {
    await input().fill("1 +");
    await t.idle();
    await input().press("Enter");
    const error = t.casError(1);
    await error.waitFor();
    await input().fill("");
    await error.waitFor({ state: "detached" });
    assert.equal(await t.aria(input(), "aria-invalid"), "false");
  });

  it("har 3D-verktøyene ett sted, gruppert", async () => {
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
    // 3D bruker samme verktøyhode øverst som 2D, med «Alle verktøy» og «Visning ▾».
    await t.page.locator(".verktoyhode").waitFor();
    await t.press(t.page.getByRole("button", { name: "Alle verktøy", exact: true }));
    const all = t.page.getByRole("dialog", { name: "Alle verktøy", exact: true });
    for (const [group, names] of [
      ["Punkter", ["Punkt"]],
      ["Linjer og plan", ["Linje", "Plan gjennom 3 punkter"]],
      ["Romfigurer", ["Kule"]],
      ["Målinger", ["Volum"]],
    ]) {
      const section = all.locator("section", {
        has: t.page.getByRole("heading", { name: group, exact: true }),
      });
      for (const name of names) await section.getByRole("button", { name, exact: true }).waitFor();
    }
    await t.press(all.getByRole("button", { name: "Lukk" }));
    await t.tool("Kule");
    await t.page
      .locator(".space .tool-guide")
      .getByText("Velg sentrum og et punkt på kula.")
      .waitFor();
    await t.page.getByRole("button", { name: "Startvisning", exact: true }).waitFor();
  });

  it("gir nytt navn fra radmenyen og viser egenskapene med pen tittel", async () => {
    await t.type("f(x) = 0.5*x^2");
    await t.type("g(x) = x");
    // Radmenyen til f (rad 1).
    const open = (item) => t.casMenuItem(1, item);
    // Egenskaper åpnes her med knappen på raden. Utenfor 3D er Egenskaper en dialog med navnet i
    // tittelen; formelen under tittelen fantes bare i Utforsk.
    const properties = await t.casProperties(1);
    await t.page.getByRole("dialog", { name: "Egenskaper for f" }).waitFor();
    await t.press(properties.getByRole("button", { name: "Ferdig" }));

    await open("Gi nytt navn …");
    const rename = t.page.getByRole("dialog", { name: "Gi f nytt navn" });
    const name = rename.getByRole("textbox", { name: "Navn" });
    await name.fill("g");
    await name.press("Enter");
    await rename.getByRole("alert").getByText("g er alt definert i rad 2.").waitFor();
    await name.fill("p");
    await name.press("Enter");
    await rename.waitFor({ state: "detached" });
    await t.until(async () => await t.named("p"), "det nye navnet");
  });

  it("Egenskaper ligger over CAS-panelet uten slør, så grafen synes, og midt i vinduet uten det", async () => {
    /** Dialogen, CAS-panelet, grafikken og «Ferdig», og om sløret er borte. */
    const places = () =>
      t.page.evaluate(() => {
        const box = (selector) => {
          const found = document.querySelector(selector)?.getBoundingClientRect();
          return found && { l: found.left, t: found.top, r: found.right, b: found.bottom };
        };
        const dialog = document.querySelector("dialog.dialog-egenskaper");
        return {
          dialog: box("dialog.dialog-egenskaper"),
          cas: box("#panel-cas"),
          done: box(".egenskaper-fot button"),
          scroll: document.querySelector(".egenskaper-innhold").clientHeight,
          clear: getComputedStyle(dialog, "::backdrop").backgroundColor === "rgba(0, 0, 0, 0)",
          modal: dialog.matches(":modal"),
        };
      });
    const inside = (a, b) => a.l >= b.l - 1 && a.r <= b.r + 1 && a.t >= b.t - 1 && a.b <= b.b + 1;
    /** Forstørringen webappen setter med større tekst. */
    const zoom = (factor) =>
      t.page.evaluate((f) => {
        document.documentElement.style.zoom = f === 1 ? "" : String(f);
      }, factor);
    await t.type("f(x) = x^2");
    try {
      for (const [width, height, factor = 1] of [
        [1440, 900],
        [1100, 600],
        [820, 900],
        [390, 844],
        [1920, 1080, 2],
      ]) {
        await t.page.setViewportSize({ width, height });
        await zoom(factor);
        await t.casProperties(1);
        const now = await places();
        assert.ok(now.modal && now.clear, "modal, uten slør");
        assert.ok(inside(now.dialog, now.cas), `utenfor CAS-panelet: ${JSON.stringify(now)}`);
        assert.ok(inside(now.done, now.dialog), `«Ferdig» synes ikke: ${JSON.stringify(now)}`);
        assert.ok(now.scroll >= 140, `rulleområdet er ${now.scroll} px`);
        await t.page.keyboard.press("Escape");
        await t.closed(t.page.locator("dialog.dialog-egenskaper"));
      }
      await zoom(1);
      // På telefon, der panelet er for lavt til dialogen, er fanene hele og ligger ikke over hverandre.
      for (const width of [390, 320]) {
        await t.page.setViewportSize({ width, height: 640 });
        await t.casProperties(1);
        const over = await t.page
          .locator("dialog.dialog-egenskaper [role=tab]")
          .evaluateAll((tabs) => tabs.filter((e) => e.scrollWidth > e.clientWidth).length);
        assert.equal(over, 0, `faner som er bredere enn plassen ved ${width} px`);
        await t.page.keyboard.press("Escape");
        await t.closed(t.page.locator("dialog.dialog-egenskaper"));
      }
      // Blir vinduet mindre mens dialogen er åpen, følger den panelet.
      await t.page.setViewportSize({ width: 1440, height: 900 });
      await t.casProperties(1);
      await t.page.setViewportSize({ width: 1100, height: 640 });
      await t.until(async () => {
        const now = await places();
        return inside(now.dialog, now.cas) && inside(now.done, now.dialog);
      }, "at dialogen følger panelet");
      await t.page.keyboard.press("Escape");
      // I 3D ligger den over CAS-panelet der.
      await t.page.setViewportSize({ width: 1440, height: 900 });
      await t.app("3D");
      await t.type("A = (1, 2, 3)");
      await t.casProperties(1);
      const space = await places();
      assert.ok(space.clear && inside(space.dialog, space.cas), JSON.stringify(space));
    } finally {
      await zoom(1);
      await t.page.setViewportSize({ width: 1440, height: 900 });
    }
  });

  it("bytter språk straks i innstillingene, og «Avbryt» setter det tilbake", async () => {
    await menu("Innstillinger …");
    const box = t.page.getByRole("dialog", { name: "Innstillinger" });
    const language = box.getByRole("combobox", { name: "Språk i appen" });
    await language.focus();
    await language.selectOption("en");
    const english = t.page.getByRole("dialog", { name: "Settings" });
    await english.waitFor();
    // Feltet er det samme, med fokus.
    assert.equal(await t.page.evaluate(() => document.activeElement.tagName), "SELECT");
    await t.press(english.getByRole("button", { name: "Cancel" }));
    await t.page.getByRole("button", { name: /^Arkiv:/ }).waitFor();
    await t.until(async () => (await t.rpc("app_settings")).language === "nb", "bokmål igjen");
  });

  it("menyknappen ytterst til høyre åpner samme meny som filnavnet, inntil høyre kant", async () => {
    const button = t.page.getByRole("button", { name: "Meny", exact: true });
    await t.press(button);
    const items = t.page.getByRole("menu", { name: "Arkiv" });
    await items.getByRole("menuitem", { name: "Lagre", exact: true }).waitFor();
    const [menuBox, buttonBox] = [await items.boundingBox(), await button.boundingBox()];
    assert.ok(menuBox.x + menuBox.width > buttonBox.x, "menyen står under knappen til høyre");
    await t.page.keyboard.press("Escape");
    await items.waitFor({ state: "detached" });
    assert.equal(
      await t.page.evaluate(() => document.activeElement?.getAttribute("aria-label")),
      "Meny",
    );
  });

  it("grupperer arkivmenyen, viser hurtigtaster og skiller nylige filer", async () => {
    await t.type("a = 1");
    await t.rpc("test_set_dialog_path", { name: "oppg1.setika" });
    await menu("Lagre");
    // Webappen har ingen nylige filer (docs/webapp.md), og nedlastingen gir ikke navnet tilbake.
    if (!WEB) await t.until(async () => (await t.page.title()) === "oppg1 – Setika", "lagringen");
    await t.press(t.page.getByRole("button", { name: /^Arkiv:/ }));
    const items = t.page.getByRole("menu", { name: "Arkiv" });
    assert.ok((await items.getByRole("separator").count()) >= (WEB ? 2 : 3)); // «Egne verktøy» er koblet ut (CUSTOM_TOOLS_ENABLED)
    if (!WEB)
      await items
        .getByRole("group", { name: "Nylige filer" })
        .getByRole("menuitem", { name: "Åpne «oppg1»" })
        .waitFor();
    const save = items.getByRole("menuitem", { name: "Lagre", exact: true });
    assert.match(await save.getAttribute("aria-keyshortcuts"), /^(Meta|Control)\+S$/);
    assert.match(await save.innerText(), /S$/);
    // «Eksporter animasjon» står sammen med den andre eksporten.
    const names = await items.getByRole("menuitem").allInnerTexts();
    const at = (start) => names.findIndex((n) => n.startsWith(start));
    assert.equal(at("Eksporter animasjon"), at("Eksporter …") + 1);
    await t.page.keyboard.press("Escape");
  });

  it("holder arkivmenyen innenfor vinduet ved 200 %", async () => {
    await menu("Innstillinger …");
    const box = t.page.getByRole("dialog", { name: "Innstillinger" });
    await box.getByRole("tab", { name: "Lesing og syn" }).click();
    await box.getByRole("combobox", { name: "Tekststørrelse" }).selectOption("28");
    await t.press(box.getByRole("button", { name: "Bruk", exact: true }));
    await box.waitFor({ state: "detached" });
    await t.until(
      () => t.page.evaluate(() => Math.abs(Number(document.documentElement.style.zoom) - 2) < 1e-6),
      "200 %",
    );
    await t.press(t.page.getByRole("button", { name: /^Arkiv:/ }));
    const found = await t.page.getByRole("menu", { name: "Arkiv" }).boundingBox();
    assert.ok(found.y >= 0 && found.y + found.height <= 900, JSON.stringify(found));
    // Det nederste valget kan rulles fram og treffes.
    await t.press(t.page.getByRole("menuitem", { name: "Innstillinger …", exact: true }));
    await box.waitFor();
  });

  it("har en ren tom tilstand i tabellen med vei til inntastingen", async () => {
    await t.show("Verditabell");
    // Tabellen nås fra en funksjon; angres den, står den tomme tilstanden igjen.
    await t.page.keyboard.press("Control+z");
    await t.page.getByText("Skriv inn en funksjon i CAS først.").waitFor();
    assert.equal(await t.page.getByRole("table").count(), 0);
    assert.equal(await t.page.getByRole("textbox", { name: "Start" }).count(), 0);
    await t.press(t.page.getByRole("button", { name: "Skriv en funksjon" }));
    await t.until(
      () => input().evaluate((e) => e === document.activeElement),
      "fokus i CAS-inntastingen",
    );
  });

  it("Kalkulator sier hva den er til og har en vei til CAS før første utregning", async () => {
    await t.app("Kalkulator");
    const purpose = t.page.getByText(/Funksjoner, likninger og grafer lager du i CAS/);
    await purpose.waitFor();
    const field = t.page.getByRole("combobox", { name: "Regnestykke" });
    await field.fill("1/2 + 1/3");
    await field.press("Enter");
    await purpose.waitFor({ state: "detached" });
    await t.page.getByRole("button", { name: "Tøm historikken" }).click();
    await t.page.getByRole("button", { name: "Åpne CAS", exact: true }).click();
    await t.casField(1).waitFor();
    assert.equal(await t.page.locator(".kalk").count(), 0, "Kalkulator er lukket");
  });

  // Skolelaptoper med Windows-skalering (E68): 1280 × 800 med 125 % gir 1008 × 536 CSS-piksler, og
  // 1366 × 768 med 125 % gir ca. 1093 × 614. Der skal knapperaden i grafikken ikke klippes av panelet
  // ved siden av, regnearket skal vise flere rader, og Egenskaper skal ha et brukbart rulleområde.
  /** Hele rader som synes i regnearket, og radhøyden. */
  const sheetRows = () =>
    t.page.locator(".sheet-body").evaluate((body) => {
      const top = body.getBoundingClientRect().top;
      // WebView2 har et vannrett rullefelt på 15 px. Headless Chromium bruker ikke plass på det, så det
      // trekkes fra her.
      const space = body.clientHeight - Math.max(0, 15 - (body.offsetHeight - body.clientHeight));
      const rows = [...body.querySelectorAll(".sheet-row")].map((e) => e.getBoundingClientRect());
      return {
        visible: rows.filter((r) => r.top >= top - 0.5 && r.bottom <= top + space + 0.5).length,
        height: rows[0].height,
      };
    });
  for (const [width, height, rows, scroll] of [
    [1008, 536, 6, 240],
    [1093, 614, 7, 300],
  ]) {
    it(`er brukbar ved ${width} × ${height} CSS-piksler (Windows-skalering)`, async () => {
      await size(width, height);
      // Knapperaden i grafikken ligger helt innenfor grafikkpanelet.
      const barInside = () =>
        t.page.evaluate(() => {
          const panel = document.querySelector(".panel-graphics").getBoundingClientRect();
          const bar = document.querySelector(".panel-graphics .corner.bottom-right");
          const box = bar.getBoundingClientRect();
          return (
            box.left >= panel.left - 1 &&
            box.right <= panel.right + 1 &&
            box.top >= panel.top - 1 &&
            box.bottom <= panel.bottom + 1
          );
        });
      await t.app("Regneark");
      await t.page.getByRole("grid").first().waitFor();
      await t.idle();
      const sheet = await sheetRows();
      assert.ok(sheet.visible >= rows, `regnearket viser ${sheet.visible} rader, ikke ${rows}`);
      assert.equal(sheet.height, 36, "radhøyden på lav flate");
      // Klikket, merkingen og redigeringsfeltet regner med den samme radhøyden som cellene tegnes med.
      const cell = t.page.locator('[data-cell="B5"]');
      await cell.dblclick();
      await t.page.keyboard.type("1234");
      const box = await cell.boundingBox();
      for (const part of [".sheet-editor", ".sheet-selection"]) {
        const other = await t.page.locator(part).boundingBox();
        near(other.y, box.y, 1);
        near(other.height, box.height, 1);
      }
      await t.page.keyboard.press("Enter");
      await t.until(async () => (await cell.textContent()) === "1234", "cellen B5");
      assert.equal(
        await cell.evaluate((e) => e.scrollHeight <= e.clientHeight),
        true,
        "teksten i cellen klippes ikke",
      );
      assert.equal(
        await barInside(),
        true,
        "knapperaden i grafikken klippes ved siden av regnearket",
      );
      await t.app("2D");
      await t.type("f(x) = x^2 - 2");
      await t.idle();
      await t.press(t.page.getByRole("button", { name: "Egenskaper for rad 1", exact: true }));
      await t.properties().waitFor();
      const scrollHeight = await t.page
        .locator(".egenskaper-innhold")
        .evaluate((e) => e.clientHeight);
      assert.ok(scrollHeight >= scroll, `rulleområdet i Egenskaper er ${scrollHeight} px`);
      // En feil i et felt øverst er synlig uten å rulle.
      const definition = t.properties().getByRole("textbox", { name: "Definisjon" });
      await definition.fill("x^2 +");
      await definition.press("Enter");
      const problem = t.properties().getByRole("alert");
      await problem.waitFor();
      assert.equal(
        await problem.evaluate((el) => {
          const box = el.getBoundingClientRect();
          const seen = document.elementFromPoint(box.left + 12, box.top + box.height / 2);
          return el.contains(seen) && box.bottom <= innerHeight;
        }),
        true,
        "feilen er synlig",
      );
    });
  }

  it("beholder øverste rad i regnearket når vinduet blir lavere", async () => {
    await size(1440, 900);
    await t.app("Regneark");
    await t.page.getByRole("grid").first().waitFor();
    const body = t.page.locator(".sheet-body");
    assert.equal((await sheetRows()).height, 40);
    await body.evaluate((e) => (e.scrollTop = 100 * 40));
    await t.idle();
    await size(1008, 536);
    await t.until(async () => (await sheetRows()).height === 36, "lavere rader");
    near(await body.evaluate((e) => e.scrollTop), 100 * 36, 1);

    // Endres høyden mens arket ikke er framme, er det samme rad øverst når det vises igjen.
    await t.app("2D");
    await size(1440, 900);
    await t.app("Regneark");
    await body.waitFor();
    await t.idle();
    assert.equal((await sheetRows()).height, 40);
    near(await body.evaluate((e) => e.scrollTop), 100 * 40, 1);
  });

  // 1280 × 800 og 1360 × 768 med 125 %.
  for (const [width, height, mode] of [
    [1008, 536, "kompakt"],
    [1072, 511, "smal"],
  ]) {
    it(`viser seks hele rader og en hel topplinje ved ${width} × ${height} (Windows-skalering)`, async () => {
      await size(width, height);
      await t.app("Regneark");
      await t.page.getByRole("grid").first().waitFor();
      for (const language of ["nn", "en", "nb"]) {
        await t.language(language);
        await t.idle();
        const { visible } = await sheetRows();
        assert.ok(visible >= 6, `${language}: regnearket viser ${visible} rader, ikke 6`);
      }
      assert.deepEqual(await topbarProblems(), []);
      const text = await t.page.locator(".filtekst").evaluate((e) => {
        const name = e.querySelector(".filnavn");
        const status = e.querySelector(".filstatus");
        return {
          lines: Math.round(name.clientHeight / parseFloat(getComputedStyle(name).lineHeight)),
          nameInside: e.scrollWidth <= e.clientWidth + 1,
          // I kompakt form står statusen bare for skjermlesere. Vises den, skal den være hel.
          status:
            status.clientWidth <= 1
              ? "skjult"
              : status.scrollWidth <= status.clientWidth + 1
                ? "hel"
                : "klippet",
        };
      });
      const status = mode === "kompakt" ? "skjult" : "hel";
      assert.deepEqual(text, { lines: 1, nameInside: true, status });
      assert.equal(await t.page.locator(".topbar").getAttribute("data-topbar"), mode);
      await t.page.getByRole("button", { name: /^Arkiv: .*Ikke lagret$/ }).waitFor();
    });
  }

  it("har import og eksport bak «Fil» i regnearket på lav flate", async () => {
    await size(1008, 536);
    await t.app("Regneark");
    const tools = t.page.getByRole("toolbar", { name: "Regnearkverktøy" });
    await t.press(tools.getByRole("button", { name: "Fil", exact: true }));
    await t.rpc("test_set_dialog_path", { name: "lav.csv" });
    await t.press(t.page.getByRole("menuitem", { name: "Eksporter CSV …" }));
    await t.until(() => existsSync(join(t.work, "lav.csv")), "filen");
    assert.equal(await t.page.getByRole("menuitem").count(), 0, "menyen lukkes etter valget");
  });

  // Smalt grafikkpanel (ca. 320 px) har knappene i en kolonne øverst til høyre. Hjelpepillen med
  // «Avbryt» skal ikke dekke dem når et verktøy er aktivt: hver knapp må treffes midt på.
  it("hjelpepillen dekker ikke knappene i smalt grafikkpanel ved 1008 × 536", async () => {
    await size(1008, 536);
    await t.app("2D");
    await t.type("f(x) = x^2 - 2");
    await t.page.getByRole("separator", { name: "Bredden på panelet" }).focus();
    await t.page.keyboard.press("End");
    await t.tool("Mangekant");
    await t.idle();
    const result = await t.page.evaluate(() => {
      const bar = document.querySelector(".panel-graphics .corner.bottom-right");
      const pill = document.querySelector(".tool-guide .hjelpepille").getBoundingClientRect();
      const buttons = [...bar.querySelectorAll("button")].map((button) => {
        const box = button.getBoundingClientRect();
        const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
        return {
          name: button.getAttribute("aria-label"),
          reachable: hit === button || button.contains(hit),
          overlapsPill:
            box.left < pill.right &&
            box.right > pill.left &&
            box.top < pill.bottom &&
            box.bottom > pill.top,
        };
      });
      return {
        column: getComputedStyle(bar).flexDirection === "column",
        buttons,
      };
    });
    assert.equal(result.column, true, "panelet er smalt nok til kolonnen");
    assert.ok(result.buttons.length >= 5, "knappene finnes");
    for (const button of result.buttons) {
      assert.equal(button.reachable, true, `${button.name} dekkes av noe annet`);
      assert.equal(button.overlapsPill, false, `${button.name} overlapper hjelpepillen`);
    }
  });

  it("knapperaden dekker ikke pekerens koordinater ved 1008 × 536 (#25)", async () => {
    await size(1008, 536);
    await t.app("2D");
    await t.idle();
    const canvas = await t.canvas().boundingBox();
    await t.page.mouse.move(canvas.x + canvas.width / 2, canvas.y + canvas.height / 3);
    const text = await t.page.getByLabel("Pekerens koordinater").boundingBox();
    const bar = t.page.locator(".panel-graphics .corner.bottom-right");
    assert.equal(await bar.evaluate((e) => getComputedStyle(e).flexDirection), "row");
    const buttons = await bar.boundingBox();
    assert.ok(text.y + text.height <= buttons.y, "koordinatene står over knapperaden");
  });

  describe("justerbar panelbredde", () => {
    const splitter = () => t.page.getByRole("separator", { name: "Bredden på panelet" });
    const now = async () => Number(await splitter().getAttribute("aria-valuenow"));
    // CAS-panelet er standard (580 piksler); Utforsk i Graf var 440.
    const panelWidth = () =>
      t.page.locator(".panel-cas").evaluate((e) => Math.round(e.getBoundingClientRect().width));

    it("har standardbredde og kan flyttes med tastatur, dra og dobbeltklikk", async () => {
      await size(1440, 900);
      await splitter().waitFor();
      assert.equal(await now(), 580);
      assert.equal(await panelWidth(), 580);
      await splitter().focus();
      await t.page.keyboard.press("ArrowRight");
      assert.equal(await now(), 600);
      assert.equal(await panelWidth(), 600);
      await t.page.keyboard.press("Shift+ArrowLeft");
      assert.equal(await now(), 520);
      await t.page.keyboard.press("Home");
      assert.equal(await now(), 280);
      await t.page.keyboard.press("End");
      const graphics = await t.page.locator(".panel-graphics").boundingBox();
      assert.ok(graphics.width >= 320, "grafikken beholder plass");
      assert.equal(await now(), await panelWidth());
      await t.page.keyboard.press("Enter");
      assert.equal(await now(), 580);
      // Dra med musen.
      const box = await splitter().boundingBox();
      await t.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await t.page.mouse.down();
      await t.page.mouse.move(box.x + box.width / 2 + 100, box.y + box.height / 2, { steps: 4 });
      await t.page.mouse.up();
      assert.equal(await now(), 680);
      await splitter().dblclick();
      assert.equal(await now(), 580);
    });

    it("følger dokumentet, og et nytt dokument får standardbredden", async () => {
      await size(1440, 900);
      await splitter().focus();
      await t.page.keyboard.press("ArrowRight");
      await t.page.keyboard.press("ArrowRight");
      assert.equal(await now(), 620);
      await t.until(
        async () =>
          (await t.rpc("view_state")).layout?.panels.some((p) => p.id === "cas" && p.size === 620),
        "at bredden er lagret i dokumentet",
      );
      await t.reload();
      await splitter().waitFor();
      assert.equal(await now(), 620);
      await t.rpc("new_document");
      await t.reload();
      await splitter().waitFor();
      assert.equal(await now(), 580, "nytt dokument starter i CAS med standardbredden");
    });

    it("er borte når kortene stables", async () => {
      await size(800, 900);
      assert.equal(await splitter().isVisible(), false);
    });
  });
});
