// Forhåndsvisningen av PDF-en (B9 fase 4, docs/besvarelse.md K9–K11, Q8, U3, U4): sidene slik de
// leveres, toppteksten fra feltene, «(ikke besvart)» og CAS-loggen som vedlegg. Selve utskriften
// til PDF gjør webviewen; den er dekket av ui/e2e-app/pdf.test.mjs.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { deflateSync } from "node:zlib";
import { start } from "./harness.mjs";

/** En ekte PNG med én farge, `width` × `height` piksler, som base64 (Rust leser størrelsen ut av den). */
function solidPng(width, height, [r, g, b]) {
  const crcTable = Array.from({ length: 256 }, (_, n) => {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  });
  const crc = (bytes) => {
    let c = 0xffffffff;
    for (const byte of bytes) c = crcTable[(c ^ byte) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  };
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const out = Buffer.alloc(8 + data.length + 4);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE(crc(body), 8 + data.length);
    return out;
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const row = Buffer.concat([Buffer.from([0]), Buffer.from(Array(width).fill([r, g, b]).flat())]);
  const raw = Buffer.concat(Array(height).fill(row));
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(raw)),
    chunk("IEND", Buffer.alloc(0)),
  ]).toString("base64");
}

let t;

describe("PDF-forhåndsvisningen", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const pages = () => t.page.locator(".delivery-preview .d-page");
  const preview = async () => {
    await t.page.getByRole("button", { name: "Forhåndsvis PDF", exact: true }).click();
    await pages().first().waitFor();
    await t.idle();
  };
  const pageTexts = () => pages().evaluateAll((all) => all.map((page) => page.innerText));
  const tab = (name) =>
    t.page
      .getByRole("tablist", { name: "Oppgave", exact: true })
      .getByRole("tab", { name, exact: true });
  const headerField = (name) => t.page.getByRole("textbox", { name, exact: true });

  /** Oppgave 1: a) med svar og en rad som er ute (○), b) uten svar. Oppgave 2: bare a). */
  async function twoTasks() {
    await t.casTypeAll("a)", "2 + 3", "x^2 = 4", "b)", "7 * 6");
    await t.rpc("cas_include", { row: 3, input: "x^2 = 4", included: false });
    await t.rpc("answer_set", { letter: "a", text: "Summen er 5." });
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.until(
      async () => (await tab("Oppgave 2").getAttribute("aria-selected")) === "true",
      "oppgave 2",
    );
    await t.casTypeAll("a)", "1 + 1");
    await t.idle();
  }

  it("valgte vedlegg følger oppgaven og viser celleverdier og kode", async () => {
    await t.rpc("sheet_set", { cell: "C7", text: "=2+3" });
    await t.rpc("sheet_set", { cell: "Z90", text: "1234" });
    await t.rpc("python_set_code", { text: "if True:\n    print(42)" });
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    const panel = t.page.locator(".answer-panel");
    for (const name of ["Regneark", "Python-kode"])
      await panel.getByRole("checkbox", { name, exact: true }).check();
    await t.idle();
    await preview();
    const texts = await pageTexts();
    // Python følger regnearket på samme side når det er plass.
    assert.equal(texts.length, 1, texts.join("|"));
    const sheet = pages().first();
    assert.deepEqual(await sheet.locator(".d-cells span").allTextContents(), [
      "5",
      "1234",
      "=2+3",
      "1234",
    ]);
    assert.deepEqual(await sheet.locator(".d-columns b").allTextContents(), [
      "#",
      "C",
      "#",
      "Z",
      "#",
      "C",
      "#",
      "Z",
    ]);
    assert.deepEqual(await pages().first().locator(".d-code").allTextContents(), [
      "if True:",
      "    print(42)",
    ]);
  });

  it("fordeler regneark, formler og diagram etter deloppgave", async () => {
    await t.rpc("sheet_paste", { cell: "A1", text: "[0, 5>\t10\n[5, 15>\t=B1\nEkstra" });
    for (const [range, property, value] of [
      ["A1", "marker", "b"],
      ["A3", "marker", "a"],
      ["B2", "border", "1"],
      ["B2", "background", "#ffefcc"],
    ])
      await t.rpc("sheet_style", { range, property, value });
    await t.rpc("sheet_chart", {
      range: "A1:B2",
      kind: "histogram",
      title: "Klasser",
      x: "Alder",
      y: "Frekvenstetthet",
      xUnit: "",
      yUnit: "",
      showValues: false,
      frequency: false,
      valueNote: "",
    });
    await t.rpc("answer_attachments", { sheet: true });
    await preview();
    const body = (await pageTexts()).join(" ");
    assert.ok(body.indexOf("Ekstra") < body.indexOf("=B1"), body);
    assert.equal(await pages().locator(".d-chart rect").count(), 2);
    assert.equal(await pages().locator(".d-cells span").filter({ hasText: "=B1" }).count(), 1);
  });

  it("skriver tallene, enheten og hvilket tall histogrammet viser i PDF-en (B30)", async () => {
    await t.rpc("sheet_paste", { cell: "A1", text: "[0, 5>\t12\n[5, 15>\t30" });
    await t.rpc("sheet_chart", {
      range: "A1:B2",
      kind: "histogram",
      title: "Klasser",
      x: "Alder",
      y: "Frekvenstetthet",
      xUnit: "år",
      yUnit: "elever per år",
      showValues: true,
      frequency: true,
      valueNote: "Tall på søylene: frekvens",
    });
    await t.rpc("answer_attachments", { sheet: true });
    await preview();
    const chart = pages().locator(".d-chart");
    assert.deepEqual(await chart.locator("text.sheet-value").allTextContents(), ["12", "30"]);
    const texts = await chart.locator("text").allTextContents();
    for (const wanted of [
      "Alder (år)",
      "Frekvenstetthet (elever per år)",
      "Tall på søylene: frekvens",
    ])
      assert.ok(texts.includes(wanted), `${wanted}: ${texts.join()}`);
  });

  it("beholder hele Python-linjen over mange sider", async () => {
    const text = "# " + "a".repeat(500_000) + "SLUTTMERKE";
    await t.rpc("python_set_code", { text });
    await t.rpc("answer_attachments", { python: true });
    await preview();
    const code = pages().locator(".d-code");
    assert.ok((await pages().count()) > 2);
    assert.equal((await code.allTextContents()).join(""), text);
    assert.ok(
      await pages()
        .locator(".d-body")
        .evaluateAll(
          (bodies) =>
            bodies.length > 0 && bodies.every((b) => b.scrollHeight <= b.clientHeight + 1),
        ),
    );
  });

  it("viser figurene fra siste Python-kjøring under utskriften, i rekkefølge, og merker dem utdatert", async () => {
    const code = "plt.show()";
    await t.rpc("python_set_code", { text: code });
    // Et stort, høyt bilde skal ikke sprenge siden: det begrenses i høyden.
    await t.rpc("python_set_run", {
      code,
      output: "ferdig\n",
      images: [
        { base64: solidPng(320, 200, [200, 30, 30]), alt: "Figur 1: rød" },
        { base64: solidPng(400, 1600, [30, 30, 200]), alt: "Figur 2: blå" },
      ],
    });
    await t.rpc("answer_attachments", { python: true });
    await preview();
    const images = pages().locator(".d-pyimage img");
    assert.deepEqual(await images.evaluateAll((all) => all.map((img) => img.alt)), [
      "Figur 1: rød",
      "Figur 2: blå",
    ]);
    // De er ferdig lastet og står etter utskriften.
    assert.ok(
      await images.evaluateAll((all) => all.every((img) => img.complete && img.naturalWidth > 0)),
    );
    const body = (await pageTexts()).join(" ");
    assert.ok(body.indexOf("ferdig") > 0 && body.indexOf("Utskrift") < body.indexOf("ferdig"));
    const order = await pages().evaluateAll((all) =>
      all
        .flatMap((page) => [...page.querySelectorAll(".d-code, .d-pyimage img")])
        .map((el) => (el.tagName === "IMG" ? el.alt : "kode")),
    );
    assert.deepEqual(order.slice(-2), ["Figur 1: rød", "Figur 2: blå"]);
    assert.ok(
      await pages()
        .locator(".d-body")
        .evaluateAll((bodies) => bodies.every((b) => b.scrollHeight <= b.clientHeight + 1)),
      "siden flyter over",
    );
    // Endret kode: bildene blir stående med utdatert-merket.
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.rpc("python_set_code", { text: "plt.plot([1])" });
    await preview();
    assert.equal(await pages().locator(".d-pyimage img").count(), 2);
    assert.ok((await pageTexts()).join(" ").includes("endret etter siste kjøring"));
    // Valgt bort: ingen bilder.
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.rpc("answer_attachments", { python: false });
    await preview();
    assert.equal(await pages().locator(".d-pyimage img").count(), 0);
  });

  it("på Linux har regnearket de samme sifrene når sidene måles som i utskriften", async () => {
    // Appen på Linux (WebKitGTK); reglene må gjelde før utskriften, ellers måles radene feil.
    await t.page.evaluate(() =>
      Object.defineProperty(navigator, "userAgent", { value: "Mozilla/5.0 (X11; Linux x86_64)" }),
    );
    await t.rpc("sheet_set", { cell: "A1", text: "98765" });
    await t.rpc("answer_attachments", { sheet: true, python: false });
    await preview();
    const numeric = await pages()
      .locator(".d-cells span")
      .first()
      .evaluate((cell) => getComputedStyle(cell).fontVariantNumeric);
    assert.equal(numeric, "normal");
  });

  it("gjentar kolonnene på hver side av et langt regneark", async () => {
    await t.rpc("sheet_paste", {
      cell: "A1",
      text: Array.from({ length: 95 }, (_, i) => String(i + 1)).join("\n"),
    });
    await t.rpc("answer_attachments", { sheet: true });
    await preview();
    const sheets = pages().filter({ has: t.page.locator(".d-cells") });
    assert.ok((await sheets.count()) > 1);
    assert.ok((await sheets.locator(".d-columns").count()) >= (await sheets.count()));
    assert.deepEqual(
      await sheets.locator(".d-cells span").allTextContents(),
      Array.from({ length: 190 }, (_, i) => String((i % 95) + 1)),
    );
  });

  it("tegner inkluderte 3D-rader i panelet og på arket", async () => {
    await t.app("3D");
    await t.casTypeAll("a)", "A := (1,2,3)", "b)", "B := (-2,-1,0)");
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    await t.page.locator(".answer-space").waitFor({ timeout: 10000 });
    await preview();
    const image = pages().locator(".d-space img");
    const pictures = async () =>
      image.evaluateAll(async (images) =>
        Promise.all(
          images.map(async (i) => {
            await i.decode();
            const canvas = document.createElement("canvas");
            canvas.width = i.naturalWidth;
            canvas.height = i.naturalHeight;
            const ctx = canvas.getContext("2d");
            ctx.drawImage(i, 0, 0);
            const pixels = new Uint32Array(
              ctx.getImageData(0, 0, canvas.width, canvas.height).data.buffer,
            );
            return { width: canvas.width, colors: new Set(pixels).size, src: i.src };
          }),
        ),
      );
    const original = await pictures();
    assert.equal(original.length, 2);
    assert.ok(original.every((i) => i.width === 960 && i.colors > 2));
    assert.ok(original[0].src !== original[1].src, "deloppgavene har ulike punkter");
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.page.locator(".space canvas").focus();
    await t.page.keyboard.press("ArrowLeft");
    await t.idle();
    await preview();
    const turned = await pictures();
    assert.equal(turned.length, 2);
    assert.ok(
      turned.every((img, i) => img.src !== original[i].src),
      "kameravinkel i begge deloppgaver",
    );
  });

  it("viser alle oppgavene fra ny side, svarene, «(ikke besvart)» og bare radene som er med", async () => {
    await twoTasks();
    await preview();
    const texts = await pageTexts();
    assert.equal(texts.length, 2, "hver oppgave på sin side");
    assert.match(texts[0], /Oppgave 1/);
    assert.match(texts[0], /Summen er 5\./);
    assert.match(texts[0], /b\)[\s\S]*\(ikke besvart\)/);
    assert.match(texts[0], /\(5\)/, "rad 5 (7 · 6) er med");
    assert.doesNotMatch(texts[0], /\(3\)/, "rad 3 er ute (○)");
    assert.match(texts[1], /Oppgave 2[\s\S]*\(ikke besvart\)/);
    for (const text of texts) assert.match(text, /side \d/, "toppteksten står på hver side");
    // Arbeidet står urørt under forhåndsvisningen.
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.casField(3).waitFor();
  });

  it("E38 (10) «(ikke besvart)» kan slås av i løsningsforslaget, og valget lagres", async () => {
    await twoTasks();
    await preview();
    assert.match((await pageTexts())[0], /\(ikke besvart\)/);
    await t.page.getByRole("checkbox", { name: /Ikke skriv «\(ikke besvart\)»/ }).check();
    await t.until(
      async () => !/\(ikke besvart\)/.test((await pageTexts()).join(" ")),
      "uten merket",
    );
    assert.equal((await t.rpc("delivery_view")).unansweredHidden, true);
    assert.match((await pageTexts())[0], /Summen er 5\./, "svarene står igjen");
  });

  it("toppteksten skrives i feltene, står på hver side og lagres i dokumentet", async () => {
    await twoTasks();
    await preview();
    await headerField("Kandidatnummer").fill("1234");
    await headerField("Fag").fill("Matematikk 1T");
    await headerField("Dato").fill("10.12.2026");
    // Sidene viser det med en gang, før motoren har det.
    const metas = () =>
      pages()
        .locator(".d-meta")
        .evaluateAll((all) => all.map((m) => m.innerText.replace(/\s+/g, " ")));
    await t.until(
      async () => (await metas()).every((m) => /Kandidat 1234 · Matematikk 1T/.test(m)),
      "toppteksten",
    );
    await t.until(async () => (await t.rpc("delivery_view")).header.date === "10.12.2026", "sendt");
    assert.deepEqual((await t.rpc("delivery_view")).header, {
      candidate: "1234",
      subject: "Matematikk 1T",
      date: "10.12.2026",
    });
    assert.equal((await t.rpc("document_state")).dirty, true);
    const all = await metas();
    assert.equal(all.length, 2);
    assert.match(all[1], /10\.12\.2026 · side 2/);
  });

  it("en topptekst som ikke er sendt, kommer med før oppgavebytte", async () => {
    await twoTasks();
    await preview();
    await headerField("Fag").fill("R1");
    // Rett til en annen oppgave, før pausen før sending er over.
    await tab("Oppgave 1").click();
    await t.idle();
    assert.equal((await t.rpc("delivery_view")).header.subject, "R1");
  });

  it("CAS-loggen som vedlegg viser hele loggen, også radene som er ute", async () => {
    await twoTasks();
    await preview();
    await t.page.getByRole("checkbox", { name: "Legg ved CAS-loggen" }).check();
    await t.until(async () => (await pageTexts()).length === 3, "vedlegget");
    const appendix = (await pageTexts())[2];
    assert.match(appendix, /Vedlegg: CAS-logg/);
    assert.match(appendix, /\(3\)/, "rad 3 (○) står i loggen");
    assert.equal((await t.rpc("delivery_view")).casLogAttached, true);
  });

  it("mange og brede rader deles på sider og holder seg innenfor sidebredden", async () => {
    const wide = Array.from({ length: 14 }, (_, i) => `x_${i + 1}`).join(" + ");
    // Svært bred: får ikke plass ved siden av figuren (punktet A), og heller ikke alene uten å krympes.
    const widest = Array.from({ length: 90 }, (_, i) => `y_${i + 1}`).join(" + ");
    const rows = ["a)", "A := (1, 2)", `${wide} + ${wide}`, widest];
    for (let i = 1; i <= 40; i++) rows.push(`${i} + ${i}`);
    for (const [i, text] of rows.entries())
      await t.rpc("cas_eval", { row: i + 1, text, mode: "exact" });
    await t.rpc("answer_set", { letter: "a", text: "Ord ".repeat(1500).trim() });
    await preview();
    const layout = await pages().evaluateAll((all) =>
      all.map((page) => {
        const body = page.querySelector(".d-body");
        const box = body.getBoundingClientRect();
        const outside = [...body.querySelectorAll(".d-row, .d-answer, .d-figure")].filter((e) => {
          const r = e.getBoundingClientRect();
          return r.right > box.right + 1 || r.bottom > box.bottom + 1;
        }).length;
        // Klippet inne i raden: innholdet er bredere enn raden.
        const clipped = [...body.querySelectorAll(".d-row")].filter(
          (e) => e.scrollWidth > e.clientWidth + 1,
        ).length;
        return {
          overflow: body.scrollHeight > body.clientHeight + 1,
          outside,
          clipped,
          stacked: body.querySelectorAll(".d-stacked .d-figure[role=img]").length,
          rows: body.querySelectorAll(".d-row").length,
        };
      }),
    );
    assert.ok(layout.length >= 3, `${layout.length} sider`);
    for (const [n, page] of layout.entries()) {
      assert.equal(page.overflow, false, `side ${n + 1} flyter over`);
      assert.equal(page.outside, 0, `side ${n + 1} har noe utenfor`);
      assert.equal(page.clipped, 0, `side ${n + 1} har en rad som er klippet`);
    }
    assert.equal(layout[0].stacked, 1, "figuren står under de brede radene");
    assert.equal(
      layout.reduce((sum, page) => sum + page.rows, 0),
      43,
      "alle radene er med, ingen to ganger",
    );
  });

  it("«Skriv ut …» viser merket som overskrift og beholder nummereringen", async () => {
    await t.casTypeAll("a)", "2 + 3", "b)", "7 * 6");
    await t.idle();
    await t.menu("Skriv ut …");
    const list = t.page.locator(".print-view ol");
    await list.waitFor();
    assert.deepEqual(await list.locator(".print-subtask h3").allInnerTexts(), ["a)", "b)"]);
    assert.equal(await list.locator(":scope > li").count(), 4, "merkene har sitt nummer");
    await t.press(t.page.locator(".print-actions").getByRole("button", { name: "Lukk" }));
    await t.page.locator(".print-view").waitFor({ state: "detached" });
  });

  it("et felt som nettopp er sendt, skrives ikke tilbake før visningen har den nye toppteksten", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await preview();
    // Visningen henger etter: den har ennå den gamle (tomme) toppteksten.
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData()).command !== "delivery_view")
        return route.fallback();
      const response = await route.fetch();
      const reply = await response.json();
      reply.ok.header = { candidate: "", subject: "", date: "" };
      await route.fulfill({ response, json: reply });
    });
    try {
      await headerField("Kandidatnummer").fill("1234");
      await t.until(
        async () => (await t.rpc("delivery_view")).header.candidate === "1234",
        "kandidaten sendt",
      );
      await t.idle();
      await headerField("Fag").fill("R1");
      await t.until(
        async () => (await t.rpc("delivery_view")).header.subject === "R1",
        "faget sendt",
      );
      assert.equal((await t.rpc("delivery_view")).header.candidate, "1234", "kandidaten står");
      assert.equal(await headerField("Kandidatnummer").inputValue(), "1234");
    } finally {
      await t.page.unrouteAll({ behavior: "wait" });
    }
  });

  it("feltene i toppteksten tar ikke imot tekst mens dokumentet byttes", async () => {
    // Under et oppgavebytte er hele arbeidsflaten med forhåndsvisningen `inert`; under et bytte av
    // dokument stenges feltene selv, som svarfeltene.
    await preview();
    const field = t.page.locator(".delivery-side input[type=text]").nth(1);
    await t.until(() => field.evaluate((e) => !e.disabled), "visningen er klar");
    let release;
    const held = new Promise((resolve) => (release = resolve));
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData()).command !== "new_document")
        return route.fallback();
      await held;
      await route.fallback();
    });
    try {
      // `t.menu` venter på et ledig grensesnitt; her holdes byttet, så menyen klikkes direkte.
      await t.page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
      await t.page.getByRole("menuitem", { name: "Ny", exact: true }).click();
      // `t.until` venter også på et ledig grensesnitt, så feltet polles direkte.
      await field.and(t.page.locator("[readonly]")).waitFor({ timeout: 10_000 });
      release();
      await t.idle();
      const fresh = t.page.locator(".delivery-side input[type=text]").nth(1);
      await t.until(() => fresh.evaluate((e) => !e.readOnly && !e.disabled), "åpent igjen");
    } finally {
      release();
      await t.page.unrouteAll({ behavior: "wait" });
    }
  });

  it("i forhåndsvisningen angrer ikke Ctrl+Z i det skjulte arbeidet, og sifrene velger ikke verktøy", async () => {
    await t.casTypeAll("1 + 1", "2 + 2");
    await t.idle();
    await preview();
    const before = (await t.rpc("cas_rows")).length;
    await t.page.locator(".delivery-scroll").focus();
    await t.page.keyboard.press("Control+z");
    await t.page.keyboard.press("Meta+z");
    await t.page.keyboard.press("2");
    await t.idle();
    assert.equal((await t.rpc("cas_rows")).length, before, "ingenting er angret");
    assert.equal(
      await t.page.locator(".body > .content").getAttribute("inert"),
      "",
      "arbeidet tar ikke imot noe",
    );
    // I «Arbeid» virker angringen som før.
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.page.locator("body").press("Control+z");
    await t.until(async () => (await t.rpc("cas_rows")).length < before, "angret i arbeidet");
  });

  // B21 Q3: `[a, b]` er en vektor og skal stå med hakeparenteser i besvarelsen og PDF-en, både i
  // inndataen og i svaret. Selve PDF-en (tekstuttrekk) er dekket av e2e-app/pdf.test.mjs.
  it("vektorer står med hakeparenteser i inndata og svar", async () => {
    await t.casTypeAll("a)", "u := [3, 4]", "u + [1, 2]");
    await preview();
    const math = await pages().evaluateAll((all) =>
      all.flatMap((page) =>
        [...page.querySelectorAll(".d-row math")].map((m) => m.textContent.replace(/\s+/g, "")),
      ),
    );
    const flat = math.join("\n");
    assert.match(flat, /\[3,4\]/, `inndata og svar med [3, 4]:\n${flat}`);
    assert.match(flat, /\[4,6\]/, `svaret [4, 6]:\n${flat}`);
    const text = (await pageTexts()).join("\n").replace(/\s+/g, "");
    assert.ok(text.includes("[3,4]") && text.includes("[4,6]"), text);
  });

  it("vedlegget viser feilmeldingene og punktene CAS laget, som under raden i CAS", async () => {
    await t.app("2D");
    assert.equal(await t.casConstruct("Sirkel", [0, 0], [2, 0]), 1, "raden fra sirkelverktøyet");
    await t.rpc("cas_eval", { row: 2, text: "1/0", mode: "exact" });
    const [circle, broken] = await t.rpc("cas_rows");
    assert.ok(circle.newPoints, "raden har nye punkter");
    assert.equal(broken.status, "error");
    await preview();
    await t.page.getByRole("checkbox", { name: "Legg ved CAS-loggen" }).check();
    await t.until(
      async () => (await pageTexts()).some((text) => /Vedlegg: CAS-logg/.test(text)),
      "vedlegget",
    );
    const appendix = (await pageTexts()).find((text) => /Vedlegg: CAS-logg/.test(text));
    assert.match(appendix, /Punkter:/);
    assert.ok(
      appendix.includes(broken.error.message),
      `feilmeldingen «${broken.error.message}» står i vedlegget`,
    );
    assert.equal(await pages().locator("button").count(), 0, "ingen knapper på sidene");
  });
});
