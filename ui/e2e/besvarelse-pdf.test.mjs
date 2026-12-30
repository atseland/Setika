// PDF-sidene (B9 fase 4, D341, docs/besvarelse.md K9–K11, Q8, U3, U4): sidene slik de leveres,
// toppteksten fra feltene i Besvarelse, «(ikke besvart)» og CAS-loggen som vedlegg. Sidene leses
// under «Eksporter PDF …» (`pdfPages`); selve utskriften til PDF gjør webviewen, og den er dekket
// av ui/e2e-app/pdf.test.mjs.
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

describe("PDF-sidene", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const sheet = () => t.page.locator(".answer-sheet");
  const openSheet = async () => {
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    await sheet().waitFor();
    await t.idle();
  };
  const pageTexts = (pages) => pages.evaluateAll((all) => all.map((page) => page.innerText));
  /** Teksten på hver side i PDF-en som eksporteres nå. */
  const exportedTexts = () => pdfPages(pageTexts);

  /**
   * PDF-sidene finnes bare under eksporten: «Eksporter PDF …» legger dem i `.delivery-print` og
   * kaller så `export_pdf`. Kallet holdes til `read` har lest sidene, og svarer at ingenting ble
   * lagret. Mens kallet holdes, blir grensesnittet ikke ledig: `read` bruker bare lokatorer (CSS,
   * ikke roller: kopien er `aria-hidden`) og `t.rpc`, ikke `t.idle`/`t.until`. `idle: false` klikker
   * eksporten uten å vente på utkast som ikke er sendt.
   */
  async function pdfPages(read, { idle = true } = {}) {
    let release;
    let asked;
    const gate = new Promise((done) => (release = done));
    const printing = new Promise((done) => (asked = done));
    if (idle) await t.idle();
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData() ?? "{}").command !== "export_pdf")
        return route.fallback();
      asked();
      await gate;
      await route.fulfill({ json: { ok: { done: false } } });
    });
    let result;
    try {
      await t.page.getByRole("button", { name: "Eksporter PDF …", exact: true }).click();
      await Promise.race([
        printing,
        new Promise((_, failed) =>
          setTimeout(() => failed(new Error("eksporten kom aldri til export_pdf")), 30_000).unref(),
        ),
      ]);
      // På skjermen har kopien høyde 0 (`delivery.css`); i utskriften får den full høyde. WebKit gir
      // tom `innerText` for innhold som er klippet bort (#134), så sidene leses med høyden de har
      // i utskriften.
      await t.page.locator(".delivery-print").evaluate((copy) => (copy.style.height = "auto"));
      result = await read(t.page.locator(".delivery-print .d-page"));
    } finally {
      release();
      await t.page.unrouteAll({ behavior: "wait" });
    }
    await t.page.locator(".delivery-print").waitFor({ state: "detached" });
    await t.idle();
    return result;
  }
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
    await openSheet();
    for (const name of ["Regneark", "Python-kode"])
      await sheet().getByRole("checkbox", { name, exact: true }).check();
    await t.idle();
    const read = await pdfPages(async (pages) => ({
      texts: await pageTexts(pages),
      cells: await pages.first().locator(".d-cells span").allTextContents(),
      columns: await pages.first().locator(".d-columns b").allTextContents(),
      code: await pages.first().locator(".d-codelines li").allTextContents(),
    }));
    // Python følger regnearket på samme side når det er plass.
    assert.equal(read.texts.length, 1, read.texts.join("|"));
    // De brukte kolonnene står i ett bånd, også når de ligger langt fra hverandre (#80).
    assert.deepEqual(read.cells, ["5", "", "", "1234", "=2+3", "", "", "1234"]);
    assert.deepEqual(read.columns, ["#", "C", "Z", "#", "C", "Z"]);
    assert.deepEqual(read.code, ["if True:", "    print(42)"]);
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
      showValues: false,
      frequency: false,
      valueNote: "",
    });
    await t.rpc("answer_attachments", { sheet: true });
    const read = await pdfPages(async (pages) => ({
      body: (await pageTexts(pages)).join(" "),
      rects: await pages.locator(".d-chart rect").count(),
      formulas: await pages.locator(".d-cells span").filter({ hasText: "=B1" }).count(),
    }));
    assert.ok(read.body.indexOf("Ekstra") < read.body.indexOf("=B1"), read.body);
    assert.equal(read.rects, 2);
    assert.equal(read.formulas, 1);
  });

  it("skriver tallene, aksenavnene og hvilket tall histogrammet viser i PDF-en (B30)", async () => {
    await t.rpc("sheet_paste", { cell: "A1", text: "[0, 5>\t12\n[5, 15>\t30" });
    await t.rpc("sheet_chart", {
      range: "A1:B2",
      kind: "histogram",
      title: "Klasser",
      x: "Alder (år)",
      y: "Frekvenstetthet",
      showValues: true,
      frequency: true,
      valueNote: "Tall på søylene: frekvens",
    });
    await t.rpc("answer_attachments", { sheet: true });
    const [values, texts] = await pdfPages(async (pages) => {
      const chart = pages.locator(".d-chart");
      return [
        await chart.locator("text.sheet-value").allTextContents(),
        await chart.locator("text").allTextContents(),
      ];
    });
    assert.deepEqual(values, ["12", "30"]);
    for (const wanted of ["Alder (år)", "Frekvenstetthet", "Tall på søylene: frekvens"])
      assert.ok(texts.includes(wanted), `${wanted}: ${texts.join()}`);
  });

  it("aksetallene har runde steg og står hele innenfor kanten, i arket, besvarelsen og PDF-en (#78, #93)", async () => {
    // Negative tall i besvarelsen (#93) og lange tall i arket (kommentaren i #93): ti sifre er
    // der et anslag under det bredeste sifferet klipper.
    await t.rpc("sheet_paste", { cell: "A1", text: "P\t3.07\nQ\t2.9\nR\t-26.63\nS\t-8.2" });
    await t.rpc("sheet_paste", { cell: "D1", text: "p\t1234567890\nq\t2345678901\nr\t3456789012" });
    for (const range of ["A1:B4", "D1:E3"])
      await t.rpc("sheet_chart", {
        range,
        kind: range === "A1:B4" ? "column" : "line",
        title: "",
        x: "",
        y: "",
        showValues: false,
        frequency: false,
        valueNote: "",
      });
    await t.rpc("answer_attachments", { sheet: true });
    /** Aksetallene (tekst og venstre kant) i hvert diagram under `root`. */
    const axes = (root) =>
      root.evaluateAll((charts) =>
        charts.map((svg) =>
          [...svg.querySelectorAll('text[text-anchor="end"]')].map((text) => ({
            text: text.textContent,
            x: text.getBBox().x,
          })),
        ),
      );
    const check = (where, charts) => {
      assert.equal(charts.length, 2, where);
      for (const ticks of charts)
        for (const { text, x } of ticks) assert.ok(x >= 0, `${where}: ${text} starter ved ${x}`);
      assert.deepEqual(
        charts[1].map((tick) => tick.text),
        ["0", "1000000000", "2000000000", "3000000000", "4000000000"],
        where,
      );
      assert.ok(
        charts[0].some((tick) => tick.text === "-30"),
        `${where}: ${JSON.stringify(charts[0])}`,
      );
    };
    await t.show("Regneark");
    await t.page.locator(".sheet-chart svg.sheet-chart-svg").first().waitFor();
    check("arket", await axes(t.page.locator(".sheet-chart svg.sheet-chart-svg")));
    await openSheet();
    check("besvarelsen", await axes(sheet().locator("svg.sheet-chart-svg")));
    check("PDF-en", await pdfPages((pages) => axes(pages.locator(".d-chart svg.sheet-chart-svg"))));
  });

  it("«Ikke med i PDF-en» viser det som mangler, og er samme valg som på arket (D204)", async () => {
    await t.rpc("sheet_set", { cell: "A1", text: "4" });
    await t.rpc("python_set_code", { text: "print(42)" });
    await openSheet();
    const list = t.page.locator(".delivery-left-out");
    const onPaper = (name) => sheet().getByRole("checkbox", { name, exact: true });
    const inList = (name) => list.getByRole("checkbox", { name, exact: true });
    await inList("Oppgave 1: kode").waitFor();
    // Blir valget ikke lagret, er boksen fortsatt tom, for innholdet er fortsatt utelatt.
    const refuse = async (route) =>
      JSON.parse(route.request().postData() ?? "{}").command === "answer_attachments"
        ? route.fulfill({ json: { error: "lagringen feilet" } })
        : route.fallback();
    await t.page.route("**/rpc", refuse);
    await inList("Oppgave 1: regneark").click();
    await t.idle();
    await t.page.unroute("**/rpc", refuse);
    assert.equal(await inList("Oppgave 1: regneark").isChecked(), false);
    await inList("Oppgave 1: regneark").click();
    await inList("Oppgave 1: regneark").waitFor({ state: "detached" });
    assert.equal(await onPaper("Regneark").isChecked(), true);
    await inList("Oppgave 1: kode").click();
    await list.waitFor({ state: "detached" });
    assert.equal(await onPaper("Python-kode").isChecked(), true);
    await onPaper("Regneark").uncheck();
    await inList("Oppgave 1: regneark").waitFor();
    assert.equal(await list.getByRole("checkbox").count(), 1);
  });

  it("en lang rad står hel på flaten, med figuren under, som i PDF-en (#64)", async () => {
    for (const [i, [text, mode]] of [
      ["a)", "exact"],
      ["h(x) := x^2 / 7", "exact"],
      ["h({1, 2, 3, 4, 5, 6, 7, 8})", "numeric"],
    ].entries())
      await t.rpc("cas_eval", { row: i + 1, text, mode });
    /** Står hver rad innenfor `.d-work`, og står figuren under radene? */
    const layout = (works) =>
      works.evaluateAll((all) =>
        all.map((work) => {
          const box = work.getBoundingClientRect();
          const rows = [...work.querySelectorAll(".d-row")].map((r) => r.getBoundingClientRect());
          const figure = work.querySelector(".d-figure")?.getBoundingClientRect();
          return {
            inside: rows.every((r) => r.right <= box.right + 1 && r.left >= box.left - 1),
            under: figure ? figure.top >= Math.max(...rows.map((r) => r.bottom)) - 1 : null,
            last: [...work.querySelectorAll(".d-row")].at(-1)?.textContent ?? "",
          };
        }),
      );
    await openSheet();
    await t.until(
      async () => (await layout(sheet().locator(".d-work")))[0]?.under === true,
      "figuren under radene på flaten",
    );
    const surface = (await layout(sheet().locator(".d-work")))[0];
    assert.ok(surface.inside && surface.last.includes("9.143"), JSON.stringify(surface));
    const pdf = (await pdfPages((pages) => layout(pages.locator(".d-work"))))[0];
    assert.deepEqual({ inside: pdf.inside, under: pdf.under }, { inside: true, under: true });
  });

  it("sju kolonner står i én tabell ved diagrammet, og tallene brytes ikke inni seg (#80)", async () => {
    await t.rpc("sheet_paste", {
      cell: "A1",
      text: [
        "1\t2\t3\t4\t5\t6\t7",
        "Eksempel\t1234\t5678\t2345\t6789\t3456\t7890",
        "Kontroll\t4321\t8765\t5432\t9876\t6543\t1987",
      ].join("\n"),
    });
    await t.rpc("sheet_chart", {
      range: "B2:G3",
      kind: "grouped",
      title: "",
      x: "",
      y: "",
      showValues: false,
      frequency: false,
      valueNote: "",
    });
    await t.rpc("answer_attachments", { sheet: true });
    /** Kolonnenavnene per tabell, og cellene som ikke får plass på én linje. */
    const table = (root) =>
      root.evaluateAll((works) =>
        works.map((work) => ({
          heads: [...work.querySelectorAll(".d-columns")].map((row) =>
            [...row.children].map((b) => b.textContent).join(""),
          ),
          broken: [...work.querySelectorAll(".d-cells > span")]
            .filter((cell) => {
              const range = document.createRange();
              range.selectNodeContents(cell);
              return new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size > 1;
            })
            .map((cell) => cell.textContent),
        })),
      );
    await openSheet();
    const want = { heads: ["#ABCDEFG", "#ABCDEFG"], broken: [] };
    await t.until(
      async () =>
        JSON.stringify((await table(sheet().locator(".d-sheet")))[0]) === JSON.stringify(want),
      "én tabell uten brutte tall på flaten",
    );
    assert.deepEqual((await pdfPages((pages) => table(pages.locator(".d-sheet"))))[0], want);
  });

  it("regnearket viser tallene som arket, avrundet etter kolonnebredden, på flaten og i PDF-en (#132)", async () => {
    await t.rpc("sheet_paste", { cell: "A1", text: "275431.6\tKroner\t=1/0\t123456789012" });
    // Kolonne D er så smal at ingen skrivemåte får plass: ###, som i arket.
    await t.rpc("sheet_column_width", { col: 3, width: 32 });
    await t.rpc("answer_attachments", { sheet: true });
    const values = (root) =>
      root.evaluateAll((works) =>
        works.map((work) =>
          [...work.querySelectorAll(".d-cells:not(.d-columns)")].map((row) =>
            [...row.querySelectorAll(":scope > span")].map((cell) => cell.textContent),
          ),
        ),
      );
    const [cell] = (await t.rpc("sheet_view", { row: 0, rows: 1, col: 0, cols: 4 })).cells.filter(
      (c) => c.col === 2,
    );
    const want = [
      ["275432", "Kroner", cell.text, "###"],
      ["275432", "Kroner", "=1/0", "###"],
    ];
    await openSheet();
    await t.until(
      async () =>
        JSON.stringify((await values(sheet().locator(".d-sheet")))[0]) === JSON.stringify(want),
      "tallene som i arket på flaten",
    );
    assert.deepEqual((await pdfPages((pages) => values(pages.locator(".d-sheet"))))[0], want);
  });

  it("beholder hele Python-linjen over mange sider", async () => {
    const text = "# " + "a".repeat(500_000) + "SLUTTMERKE";
    await t.rpc("python_set_code", { text });
    await t.rpc("answer_attachments", { python: true });
    const read = await pdfPages(async (pages) => ({
      count: await pages.count(),
      code: (await pages.locator(".d-codelines li").allTextContents()).join(""),
      fits: await pages
        .locator(".d-body")
        .evaluateAll(
          (bodies) =>
            bodies.length > 0 && bodies.every((b) => b.scrollHeight <= b.clientHeight + 1),
        ),
    }));
    assert.ok(read.count > 2, `${read.count} sider`);
    assert.equal(read.code, text);
    assert.ok(read.fits, "ingen side flyter over");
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
    const read = await pdfPages(async (pages) => {
      const images = pages.locator(".d-plots img");
      return {
        alts: await images.evaluateAll((all) => all.map((img) => img.alt)),
        loaded: await images.evaluateAll((all) =>
          all.every((img) => img.complete && img.naturalWidth > 0),
        ),
        body: (await pageTexts(pages)).join(" "),
        order: await pages.evaluateAll((all) =>
          all
            .flatMap((page) => [...page.querySelectorAll(".d-codelines li, .d-code, .d-plots img")])
            .map((el) => (el.tagName === "IMG" ? el.alt : "kode")),
        ),
        fits: await pages
          .locator(".d-body")
          .evaluateAll((bodies) => bodies.every((b) => b.scrollHeight <= b.clientHeight + 1)),
      };
    });
    assert.deepEqual(read.alts, ["Figur 1: rød", "Figur 2: blå"]);
    // De er ferdig lastet og står etter utskriften.
    assert.ok(read.loaded);
    const body = read.body;
    assert.ok(body.indexOf("ferdig") > 0 && body.indexOf("Utskrift") < body.indexOf("ferdig"));
    assert.deepEqual(read.order.slice(-2), ["Figur 1: rød", "Figur 2: blå"]);
    assert.ok(read.fits, "siden flyter over");
    // Endret kode: bildene blir stående med utdatert-merket.
    await t.rpc("python_set_code", { text: "plt.plot([1])" });
    const changed = await pdfPages(async (pages) => ({
      images: await pages.locator(".d-plots img").count(),
      body: (await pageTexts(pages)).join(" "),
    }));
    assert.equal(changed.images, 2);
    assert.ok(changed.body.includes("endret etter siste kjøring"));
    // Valgt bort: ingen bilder.
    await t.rpc("answer_attachments", { python: false });
    assert.equal(await pdfPages((pages) => pages.locator(".d-plots img").count()), 0);
  });

  it("på Linux har regnearket de samme sifrene når sidene måles som i utskriften", async () => {
    // Appen på Linux (WebKitGTK); reglene må gjelde før utskriften, ellers måles radene feil.
    await t.page.evaluate(() =>
      Object.defineProperty(navigator, "userAgent", { value: "Mozilla/5.0 (X11; Linux x86_64)" }),
    );
    await t.rpc("sheet_set", { cell: "A1", text: "98765" });
    await t.rpc("answer_attachments", { sheet: true, python: false });
    const numeric = await pdfPages((pages) =>
      pages
        .locator(".d-cells span")
        .first()
        .evaluate((cell) => getComputedStyle(cell).fontVariantNumeric),
    );
    assert.equal(numeric, "normal");
  });

  it("gjentar kolonnene på hver side av et langt regneark", async () => {
    await t.rpc("sheet_paste", {
      cell: "A1",
      text: Array.from({ length: 95 }, (_, i) => String(i + 1)).join("\n"),
    });
    await t.rpc("answer_attachments", { sheet: true });
    const read = await pdfPages(async (pages) => {
      const sheets = pages.filter({ has: t.page.locator(".d-cells") });
      return {
        pages: await sheets.count(),
        columns: await sheets.locator(".d-columns").count(),
        cells: await sheets.locator(".d-cells span").allTextContents(),
      };
    });
    assert.ok(read.pages > 1);
    assert.ok(read.columns >= read.pages);
    assert.deepEqual(
      read.cells,
      Array.from({ length: 190 }, (_, i) => String((i % 95) + 1)),
    );
  });

  it("tegner inkluderte 3D-rader i besvarelsen og på arket", async () => {
    await t.app("3D");
    await t.casTypeAll("a)", "A := (1,2,3)", "b)", "B := (-2,-1,0)");
    await openSheet();
    await sheet().locator(".d-space img").first().waitFor({ timeout: 10000 });
    const pictures = (pages) =>
      pages.locator(".d-space img").evaluateAll(async (images) =>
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
    const original = await pdfPages(pictures);
    assert.equal(original.length, 2);
    assert.ok(original.every((i) => i.width === 960 && i.colors > 2));
    assert.ok(original[0].src !== original[1].src, "deloppgavene har ulike punkter");
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.page.locator(".space canvas").focus();
    await t.page.keyboard.press("ArrowLeft");
    await t.idle();
    const turned = await pdfPages(pictures);
    assert.equal(turned.length, 2);
    assert.ok(
      turned.every((img, i) => img.src !== original[i].src),
      "kameravinkel i begge deloppgaver",
    );
  });

  it("viser alle oppgavene fra ny side, svarene, «(ikke besvart)» og bare radene som er med", async () => {
    await twoTasks();
    await openSheet();
    const texts = await exportedTexts();
    assert.equal(texts.length, 2, "hver oppgave på sin side");
    assert.match(texts[0], /Oppgave 1/);
    assert.match(texts[0], /Summen er 5\./);
    assert.match(texts[0], /b\)[\s\S]*\(ikke besvart\)/);
    assert.match(texts[0], /\(5\)/, "rad 5 (7 · 6) er med");
    assert.doesNotMatch(texts[0], /\(3\)/, "rad 3 er ute (○)");
    assert.match(texts[1], /Oppgave 2[\s\S]*\(ikke besvart\)/);
    for (const text of texts) assert.match(text, /side \d/, "toppteksten står på hver side");
    // Arbeidet står urørt under besvarelsen.
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.casField(3).waitFor();
  });

  it("E38 (10) «(ikke besvart)» kan slås av i løsningsforslaget, og valget lagres", async () => {
    await twoTasks();
    await openSheet();
    assert.match((await exportedTexts())[0], /\(ikke besvart\)/);
    await sheet()
      .getByRole("checkbox", { name: /Ikke skriv «\(ikke besvart\)»/ })
      .check();
    await t.until(async () => (await t.rpc("delivery_view")).unansweredHidden, "valget lagret");
    const texts = await exportedTexts();
    assert.doesNotMatch(texts.join(" "), /\(ikke besvart\)/, "uten merket");
    assert.match(texts[0], /Summen er 5\./, "svarene står igjen");
  });

  it("toppteksten skrives i feltene, står på hver side og lagres i dokumentet", async () => {
    await twoTasks();
    await openSheet();
    await headerField("Kandidatnummer").fill("1234");
    await headerField("Fag").fill("Matematikk 1T");
    await headerField("Dato").fill("10.12.2026");
    // Rett til eksporten, før pausen før sending er over: sidene har det likevel.
    const all = await pdfPages(
      (pages) =>
        pages
          .locator(".d-meta")
          .evaluateAll((all) => all.map((m) => m.innerText.replace(/\s+/g, " "))),
      { idle: false },
    );
    for (const meta of all) assert.match(meta, /Kandidat 1234 · Matematikk 1T/);
    assert.deepEqual((await t.rpc("delivery_view")).header, {
      candidate: "1234",
      subject: "Matematikk 1T",
      date: "10.12.2026",
    });
    assert.equal((await t.rpc("document_state")).dirty, true);
    assert.equal(all.length, 2);
    assert.match(all[1], /10\.12\.2026 · side 2/);
  });

  // #66: sifrene i tekstsvar og topptekst står i CAS-radenes skrift (Lete Sans Math), så null ikke
  // har skråstrek; bokstavene beholder tekstskriften. Skriften må også være lastet før sidene måles.
  it("sifrene i tekstsvar og topptekst har CAS-radenes skrift, i forhåndsvisningen og PDF-en", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await t.rpc("answer_set", { letter: "a", text: "Svaret er 2000 og 0,5." });
    await openSheet();
    await headerField("Kandidatnummer").fill("1009");
    /** Skriftlista og om sifferskriften er lastet for `0`, for hvert element. */
    const fonts = (nodes) =>
      nodes.evaluateAll((all) =>
        all.map((node) => {
          const style = getComputedStyle(node);
          return {
            family: style.fontFamily,
            loaded: document.fonts.check(`${style.fontSize} "Setika sifre"`, "0"),
          };
        }),
      );
    const want = (got, where) => {
      assert.ok(got.length > 0, where);
      for (const { family, loaded } of got) {
        // WebKit skriver navnene uten anførselstegn.
        assert.match(family, /^"?Setika sifre"?, "?Atkinson Hyperlegible Next/, where);
        assert.ok(loaded, `${where}: sifferskriften er ikke lastet`);
      }
    };
    await t.until(
      async () => (await fonts(sheet().locator(".d-answer"))).every((f) => f.loaded),
      "sifferskriften i forhåndsvisningen",
    );
    want(await fonts(sheet().locator(".d-answer")), "tekstsvaret i forhåndsvisningen");
    want(await fonts(headerField("Kandidatnummer")), "toppteksten i forhåndsvisningen");
    const pdf = await pdfPages(
      async (pages) => ({
        answers: await fonts(pages.locator(".d-answer")),
        meta: await fonts(pages.locator(".d-meta")),
      }),
      { idle: false },
    );
    want(pdf.answers, "tekstsvaret i PDF-en");
    want(pdf.meta, "toppteksten i PDF-en");
    // Med STIX som matteskrift får sifrene STIX-sifrene, som CAS-radene.
    await t.page.evaluate(() => {
      document.documentElement.dataset.mathFont = "stix";
    });
    const stix = () =>
      sheet()
        .locator(".d-answer")
        .evaluateAll((all) =>
          all.map((node) => {
            const style = getComputedStyle(node);
            const face = `${style.fontSize} "Setika sifre STIX"`;
            return { family: style.fontFamily, loaded: document.fonts.check(face, "0") };
          }),
        );
    await t.until(async () => (await stix()).every((f) => f.loaded), "STIX-sifrene");
    for (const { family } of await stix())
      assert.match(family, /^"?Setika sifre STIX"?, "?Atkinson Hyperlegible Next/);
    await t.page.evaluate(() => {
      document.documentElement.dataset.mathFont = "lete";
    });
  });

  it("en topptekst som ikke er sendt, kommer med før oppgavebytte", async () => {
    await twoTasks();
    await openSheet();
    await headerField("Fag").fill("R1");
    // Rett til en annen oppgave, før pausen før sending er over.
    await tab("Oppgave 1").click();
    await t.idle();
    assert.equal((await t.rpc("delivery_view")).header.subject, "R1");
  });

  it("CAS-loggen som vedlegg viser hele loggen, også radene som er ute", async () => {
    await twoTasks();
    await openSheet();
    await sheet().getByRole("checkbox", { name: "Legg ved CAS-loggen" }).check();
    await t.until(async () => (await t.rpc("delivery_view")).casLogAttached, "valget lagret");
    const texts = await exportedTexts();
    assert.equal(texts.length, 3, "vedlegget på egen side");
    const appendix = texts[2];
    assert.match(appendix, /Vedlegg: CAS-logg/);
    assert.match(appendix, /\(3\)/, "rad 3 (○) står i loggen");
    assert.equal((await t.rpc("delivery_view")).casLogAttached, true);
  });

  // #85: en deloppgave som er nesten like høy som en side, deles under overskriftene i stedet for
  // å flytte dem til side 2 og la side 1 stå tom. Tekstsvaret vokser med en halv linje om gangen,
  // så en av høydene havner mellom plassen under «Oppgave 1» og en hel side.
  it("første side blir aldri tom når første deloppgave er nesten like høy som en side (#85)", async () => {
    const rows = ["a)", "f(x) := x^3 - 4x"];
    for (let i = 3; i <= 14; i++) rows.push(`${i} * 7`);
    for (const [i, text] of rows.entries())
      await t.rpc("cas_eval", { row: i + 1, text, mode: "exact" });
    const layouts = [];
    for (let n = 1; n <= 14; n++) {
      await t.rpc("answer_set", {
        letter: "a",
        text: "Grafen stiger og synker mellom nullpunktene. ".repeat(n).trim(),
      });
      const layout = await pdfPages((pages) =>
        pages.evaluateAll((all) =>
          all.map((page) => ({
            letters: [...page.querySelectorAll(".d-letter")].map((h) => h.textContent),
            content: page.querySelectorAll(".d-row, .d-figure, .d-answer").length,
          })),
        ),
      );
      layouts.push(layout);
      assert.deepEqual(layout[0].letters, ["a)"], `${n}: ${JSON.stringify(layout)}`);
      for (const page of layout)
        assert.ok(page.content > 0, `${n}: tom side ${JSON.stringify(layout)}`);
    }
    // Skanningen nådde høyden der a) ikke lenger får plass på side 1 alene.
    assert.ok(layouts.at(-1).length > 1, JSON.stringify(layouts.at(-1)));
  });

  // D341: en deloppgave som ikke får plass nederst på siden, flyttes hel til neste side.
  it("deler oppgaven mellom deloppgaver, aldri inne i en deloppgave som får plass på en side", async () => {
    // Hver for seg får a) og b) plass på en side, men ikke sammen.
    const rows = ["a)"];
    for (let i = 1; i <= 10; i++) rows.push(`${i} + ${i}`);
    rows.push("b)");
    for (let i = 1; i <= 12; i++) rows.push(`${100 + i} + 1`);
    for (const [i, text] of rows.entries())
      await t.rpc("cas_eval", { row: i + 1, text, mode: "exact" });
    const layout = await pdfPages((pages) =>
      pages.evaluateAll((all) =>
        all.map((page) => ({
          letters: [...page.querySelectorAll(".d-letter")].map((h) => h.textContent),
          rows: page.querySelectorAll(".d-row").length,
        })),
      ),
    );
    assert.deepEqual(layout, [
      { letters: ["a)"], rows: 10 },
      { letters: ["b)"], rows: 12 },
    ]);
  });

  it("en bred formel i et tekstsvar krympes til linja i PDF-en, ikke klippet", async () => {
    await t.casTypeAll("a)", "2 + 3");
    const wide = Array.from({ length: 40 }, (_, n) => `x_{${n}}`).join("+");
    await t.rpc("answer_set", { letter: "a", text: `Summen er \\(${wide}\\).` });
    const fit = await pdfPages((pages) =>
      pages.first().evaluate((page) => {
        const answer = page.querySelector(".d-answer");
        const math = answer.querySelector(".ta-math");
        const line = answer.getBoundingClientRect();
        const box = math.getBoundingClientRect();
        return { left: box.left >= line.left - 1, right: box.right <= line.right + 1 };
      }),
    );
    assert.deepEqual(fit, { left: true, right: true });
  });

  // F2a: en brøk i inntastingen sto rett på brøken i svaret under, og to brøker i et tekstsvar på
  // hver sin linje rørte hverandre (i WebKit slutter MathML-boksen der blekket slutter). Avstanden
  // måles mellom innholdet i formlene (`semantics > :first-child`), ikke `math`-boksene rundt.
  it("høye formler i rader og tekstsvar står ikke oppå linja over eller under (F2a)", async () => {
    await t.casTypeAll("a)", "2/3+1/4", "sqrt(2)/3 + 2^(1/2)");
    await t.rpc("answer_set", { letter: "a", text: "\\(\\frac{1}{4}\\)\n\\(\\frac{3}{4}\\)" });
    const gaps = await pdfPages((pages) =>
      pages.first().evaluate((page) => {
        const content = (parent) =>
          [...parent.querySelectorAll("semantics > :first-child")].map((n) =>
            n.getBoundingClientRect(),
          );
        const rows = [...page.querySelectorAll(".d-math")].map((math) => {
          const input = content(math.querySelector(".d-in"));
          const output = content(math.querySelector(".d-out"));
          return Math.min(...output.map((r) => r.top)) - Math.max(...input.map((r) => r.bottom));
        });
        const [first, second] = [...page.querySelectorAll(".d-answer")].flatMap(content);
        return { rows, answer: second.top - first.bottom };
      }),
    );
    // 0,2 em over og under hver formel: minst 5 px (Chromium ga 0 og 4,5 px uten).
    assert.equal(gaps.rows.length, 2);
    for (const gap of [...gaps.rows, gaps.answer]) assert.ok(gap >= 5, JSON.stringify(gaps));
  });

  // F2b: variablene i et tekstsvar sto rett i PDF-en; de skal se ut som variablene i radene.
  it("variablene i tekstsvar står kursiv i samme skrift som i radene (F2b)", async () => {
    await t.casTypeAll("a)", "x^2 = 2");
    await t.rpc("answer_set", { letter: "a", text: "Svaret er \\(x^2 = 2\\)." });
    const styles = await pdfPages((pages) =>
      pages.first().evaluate((page) =>
        [".d-math mi", ".d-answer mi"].map((selector) => {
          const mi = page.querySelector(selector);
          const style = getComputedStyle(mi);
          return [mi.textContent, style.fontStyle, style.fontFamily];
        }),
      ),
    );
    assert.equal(styles[0][1], "italic", JSON.stringify(styles));
    assert.deepEqual(styles[1], styles[0]);
  });

  it("mange og brede rader deles på sider og holder seg innenfor sidebredden", async () => {
    const wide = Array.from({ length: 14 }, (_, i) => `x_${i + 1}`).join(" + ");
    // Svært bred: brytes ved siden av figuren (punktet A).
    const widest = Array.from({ length: 90 }, (_, i) => `y_${i + 1}`).join(" + ");
    const rows = ["a)", "A := (1, 2)", `${wide} + ${wide}`, widest];
    for (let i = 1; i <= 40; i++) rows.push(`${i} + ${i}`);
    for (const [i, text] of rows.entries())
      await t.rpc("cas_eval", { row: i + 1, text, mode: "exact" });
    await t.rpc("answer_set", { letter: "a", text: "Ord ".repeat(1500).trim() });
    const layout = await pdfPages((pages) =>
      pages.evaluateAll((all) =>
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
      ),
    );
    assert.ok(layout.length >= 3, `${layout.length} sider`);
    for (const [n, page] of layout.entries()) {
      assert.equal(page.overflow, false, `side ${n + 1} flyter over`);
      assert.equal(page.outside, 0, `side ${n + 1} har noe utenfor`);
      assert.equal(page.clipped, 0, `side ${n + 1} har en rad som er klippet`);
    }
    // D341: lange rader brytes ved siden av figuren i stedet for å skyve den under.
    assert.equal(layout[0].stacked, 0, "figuren står ved siden av radene");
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
    await openSheet();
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
    // Under et oppgavebytte er hele arbeidsflaten med besvarelsen `inert`; under et bytte av
    // dokument stenges feltene selv, som svarfeltene.
    await openSheet();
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

  // Ctrl+Z i besvarelsen angrer som Angre-knappen (E122); det dekker besvarelse.test.mjs.
  it("i besvarelsen velger sifrene ikke verktøy, og arbeidet bak tar ikke imot noe", async () => {
    await t.casTypeAll("1 + 1", "2 + 2");
    await t.idle();
    await openSheet();
    const before = (await t.rpc("cas_rows")).length;
    await t.page.evaluate(() => document.activeElement?.blur?.());
    await t.page.keyboard.press("2");
    await t.idle();
    assert.equal((await t.rpc("cas_rows")).length, before, "ingen rad er endret");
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
    const [math, texts] = await pdfPages(async (pages) => [
      await pages.evaluateAll((all) =>
        all.flatMap((page) =>
          [...page.querySelectorAll(".d-row math")].map((m) => m.textContent.replace(/\s+/g, "")),
        ),
      ),
      await pageTexts(pages),
    ]);
    const flat = math.join("\n");
    assert.match(flat, /\[3,4\]/, `inndata og svar med [3, 4]:\n${flat}`);
    assert.match(flat, /\[4,6\]/, `svaret [4, 6]:\n${flat}`);
    const text = texts.join("\n").replace(/\s+/g, "");
    assert.ok(text.includes("[3,4]") && text.includes("[4,6]"), text);
  });

  it("vedlegget viser feilmeldingene og punktene CAS laget, som under raden i CAS", async () => {
    await t.app("2D");
    assert.equal(await t.casConstruct("Sirkel", [0, 0], [2, 0]), 1, "raden fra sirkelverktøyet");
    await t.rpc("cas_eval", { row: 2, text: "1/0", mode: "exact" });
    const [circle, broken] = await t.rpc("cas_rows");
    assert.ok(circle.newPoints, "raden har nye punkter");
    assert.equal(broken.status, "error");
    await openSheet();
    await sheet().getByRole("checkbox", { name: "Legg ved CAS-loggen" }).check();
    await t.until(async () => (await t.rpc("delivery_view")).casLogAttached, "valget lagret");
    const [texts, buttons] = await pdfPages(async (pages) => [
      await pageTexts(pages),
      await pages.locator("button").count(),
    ]);
    const appendix = texts.find((text) => /Vedlegg: CAS-logg/.test(text));
    assert.ok(appendix, "vedlegget");
    assert.match(appendix, /Punkter:/);
    assert.ok(
      appendix.includes(broken.error.message),
      `feilmeldingen «${broken.error.message}» står i vedlegget`,
    );
    assert.equal(buttons, 0, "ingen knapper på sidene");
  });
});
