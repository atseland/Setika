// Python som deloppgave: kode og utskrift per bokstav, og at utskriften i besvarelsen og PDF-en
// alltid hører til koden som vises (kjør, endre, kjør på nytt, bytt deloppgave, tøm koden).
import assert from "node:assert/strict";
import { after, before, beforeEach, test } from "node:test";
import { start } from "./python-harness.mjs";

let app;
before(async () => (app = await start()));
after(() => app?.stop());
beforeEach(() => app.fresh());

const page = () => app.page;
const chip = () => page().locator(".python-outdated");
const stored = (letter) => app.rpc("python_code", { letter });

/** Kjør og vent til utskriften er lagret i dokumentet. */
async function runAndStore(letter) {
  await app.run();
  await app.finished();
  await app.until(async () => (await stored(letter)).ran, "lagret utskrift");
}

/** Besvarelsen (`delivery_view`) for oppgaven som er valgt. */
async function activeTask() {
  const { active } = await app.rpc("task_list");
  return (await app.rpc("delivery_view")).tasks.find((task) => task.source === active);
}

const sheet = () => page().locator(".answer-sheet");
const openSheet = async () => {
  await page().getByRole("button", { name: "Besvarelse", exact: true }).click();
  await sheet().waitFor();
  await app.idle();
};
/** Tilbake til «Arbeid»: arbeidet under flaten tar ikke imot noe mens Besvarelse står. */
const toWork = async () => {
  await page().getByRole("button", { name: "Arbeid", exact: true }).click();
  await sheet().waitFor({ state: "detached" });
  await app.idle();
};
/** Python-delen til `letter` i besvarelsen; `null`: programmet uten deloppgave (står i oppgaven). */
const sheetPython = (letter) =>
  letter
    ? sheet().locator(`.answer-section[data-letter="${letter}"]`)
    : sheet().locator(".answer-task").first().locator(":scope > .d-python, :scope > .d-pyrun");
/** Merket «Koden er endret etter siste kjøring» i en Python-del. */
const outdatedMark = (part) =>
  part.locator(".d-outdated", { hasText: /endret etter siste kjøring/ });

/**
 * PDF-sidene finnes bare under eksporten: «Eksporter PDF …» legger dem i `.delivery-print` og kaller
 * så `export_pdf`. Kallet holdes til `read` har lest sidene, og svarer at ingenting ble lagret. Mens
 * kallet holdes, blir grensesnittet ikke ledig: `read` bruker bare lokatorer og `app.rpc`.
 */
async function pdfPages(read) {
  let release;
  let asked;
  const gate = new Promise((done) => (release = done));
  const printing = new Promise((done) => (asked = done));
  let answered = Promise.resolve();
  const hold = async (route) => {
    if (JSON.parse(route.request().postData() ?? "{}").command !== "export_pdf")
      return route.fallback();
    answered = gate.then(() => route.fulfill({ json: { ok: { done: false } } }));
    asked();
    await answered;
  };
  await app.idle();
  await page().route("**/rpc", hold);
  let result;
  try {
    await page().getByRole("button", { name: "Eksporter PDF …", exact: true }).click();
    await Promise.race([
      printing,
      new Promise((_, failed) =>
        setTimeout(() => failed(new Error("eksporten kom aldri til export_pdf")), 30_000).unref(),
      ),
    ]);
    result = await read(page().locator(".delivery-print .d-page"));
  } finally {
    release();
    // Svaret på utskriften må være sendt før ruten fjernes.
    await answered;
    await page().unroute("**/rpc", hold);
  }
  await page().locator(".delivery-print").waitFor({ state: "detached" });
  await app.idle();
  return result;
}

/** Teksten på PDF-sidene. */
async function previewText() {
  await app.rpc("answer_attachments", { python: true });
  return (await pdfPages((pages) => pages.allInnerTexts())).join("\n");
}

test("kjør, endre, kjør på nytt: utskriften hører til koden, også i PDF-en", async () => {
  await app.subtask("a");
  await app.setCode("print('først')");
  await runAndStore("a");
  assert.equal(await chip().count(), 0);
  let text = await previewText();
  assert.match(text, /print\('først'\)/);
  assert.match(text, /Utskrift/);
  assert.match(text, /først/);
  assert.doesNotMatch(text, /endret etter siste kjøring/);

  // Endret kode uten ny kjøring: utskriften beholdes, men merkes utdatert.
  await app.setCode("print('så')");
  await chip().waitFor();
  await app.until(async () => (await stored("a")).outdated, "utdatert i Rust");
  text = await previewText();
  assert.match(text, /print\('så'\)/);
  assert.match(text, /endret etter siste kjøring/);
  assert.match(text, /først/);

  await runAndStore("a");
  await app.until(async () => (await chip().count()) === 0, "merket borte");
  text = await previewText();
  assert.doesNotMatch(text, /endret etter siste kjøring/);
  assert.match(text, /så/);
});

// T26: eksempelet som vises i et nytt dokument, er ikke lagret før eleven skriver noe. Kjøres det
// uendret, skal utskriften lagres under programmet, ikke kastes med «programmet er borte».
test("eksempelet kjørt uendret: utskriften lagres, uten varsel om at programmet er borte", async () => {
  assert.equal((await stored(null)).text, "");
  await app.run();
  await app.answerField().waitFor({ timeout: 120_000 });
  await app.answerField().fill("Ada");
  await app.answerField().press("Enter");
  await app.finished();
  await app.until(async () => (await stored(null)).ran, "utskriften lagret uten deloppgave");
  assert.match((await stored(null)).text, /matplotlib/);
  await app.idle();
  assert.equal(
    await page()
      .locator(".toast")
      .filter({ hasText: /programmet er borte/ })
      .count(),
    0,
  );
});

test("en feil som utskrift: feilmeldingen står i besvarelsen", async () => {
  await app.subtask("a");
  await app.setCode("print(1/0)");
  await runAndStore("a");
  const text = await previewText();
  assert.match(text, /ZeroDivisionError/);
});

test("hver deloppgave har sin egen kode, og de byttes uten å miste noe", async () => {
  await app.subtask("a");
  await app.setCode("x = 'A'");
  await app.subtask("b");
  await app.setCode("x = 'B'");
  await app.subtask("a");
  await app.until(
    async () => /x = 'A'/.test(await page().locator(".cm-content").innerText()),
    "a) tilbake",
  );
  assert.equal((await stored("a")).text, "x = 'A'");
  assert.equal((await stored("b")).text, "x = 'B'");
  assert.equal((await stored(null)).text, "");
});

test("tømmer eleven koden, forsvinner programmet og utskriften", async () => {
  await app.subtask("a");
  await app.setCode("print('bort')");
  await runAndStore("a");
  await app.setCode("");
  await app.until(async () => (await stored("a")).text === "", "programmet borte");
  assert.equal((await stored("a")).ran, false);
  const text = await previewText();
  assert.doesNotMatch(text, /bort/);
});

/** Python-delen til en bokstav i besvarelsen; tilbake til «Arbeid» etterpå. */
async function answerPanelPython(letter) {
  await app.rpc("answer_attachments", { python: true });
  await openSheet();
  const box = sheetPython(letter);
  await box.locator(".d-python").waitFor();
  const text = await box.innerText();
  await toWork();
  return text;
}

test("besvarelsen viser koden og den kortede utskriften, og merker utdatert", async () => {
  await app.subtask("a");
  await app.setCode("for i in range(30):\n    print('linje', i)");
  await runAndStore("a");
  let text = await answerPanelPython("a");
  assert.match(text, /for i in range\(30\)/);
  assert.match(text, /linje 0/);
  assert.match(text, /\(20 linjer utelatt\)/);
  assert.match(text, /linje 29/);
  assert.doesNotMatch(text, /linje 12/);
  assert.doesNotMatch(text, /endret etter siste kjøring/);
  await app.setCode("print('ny')");
  await app.until(async () => (await stored("a")).outdated, "utdatert i Rust");
  text = await answerPanelPython("a");
  assert.match(text, /print\('ny'\)/);
  assert.match(text, /endret etter siste kjøring/);
});

const ASK = 'n = input("n? ")\nprint("fikk", n)';
const outputOf = async (letter) =>
  (await activeTask()).python?.find((p) => p.letter === letter)?.output?.head;

// E60: programmet har en id i økten som følger det til det nye navnet.
test("nytt navn mens programmet venter på input(): utskriften lagres under det nye navnet, og panelet følger programmet", async () => {
  await app.subtask("a");
  // Programmet skriver også en fil: den finnes bare i kjøreresultatet i panelet.
  await app.setCode(`${ASK}\nopen("svar.txt", "w").write(n)`);
  await app.until(async () => (await stored("a")).text !== "", "koden er lagret");
  await app.run();
  await app.answerField().waitFor();
  await app.rpc("sheet_style", { range: "a", property: "rename", value: "b" });
  await app.answerField().fill("7");
  await app.answerField().press("Enter");
  await app.finished();
  await app.until(async () => (await stored("b")).ran, "utskriften lagret under b");
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("b"), ["n? 7", "fikk 7"]);
  assert.equal((await stored("a")).text, "");
  await app.until(
    async () => (await app.panel().getAttribute("data-subtask")) === "b",
    "panelet viser b",
  );
  await app.idle();
  assert.equal(
    await page()
      .locator(".toast")
      .filter({ hasText: /programmet er borte/ })
      .count(),
    0,
  );
  // Bare navnet er byttet: kjøringen, utskriften og filen står i panelet (B2).
  assert.match(await app.output().innerText(), /fikk 7/);
  await page().getByRole("button", { name: "Last ned svar.txt" }).waitFor();
  assert.equal(await app.panel().getByText("Koden er endret").count(), 0);
});

test("lik kode i a) og b): tømmes b) mens programmet kjører, overskrives ikke utskriften til a)", async () => {
  await app.subtask("a");
  await app.setCode(ASK);
  await app.until(async () => (await stored("a")).text !== "", "lagret");
  await app.run();
  await app.answerField().waitFor();
  await app.answerField().fill("1");
  await app.answerField().press("Enter");
  await app.finished();
  await app.until(async () => (await stored("a")).ran, "a kjørt");
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("a"), ["n? 1", "fikk 1"]);

  await app.subtask("b");
  await app.setCode(ASK);
  await app.until(async () => (await stored("b")).text !== "", "lagret");
  await app.run();
  await app.answerField().waitFor();
  await app.setCode("");
  await app.until(async () => (await stored("b")).text === "", "b tømt");
  await app.answerField().fill("2");
  await app.answerField().press("Enter");
  await app.finished();
  await page()
    .locator(".toast")
    .filter({ hasText: /programmet er borte/ })
    .waitFor();
  assert.deepEqual(await outputOf("a"), ["n? 1", "fikk 1"]);
  assert.equal((await stored("b")).ran, false);
});

test("programmet uten deloppgave vises én gang i besvarelsen, også med CAS-rader", async () => {
  await app.rpc("cas_eval", { row: 1, text: "1 + 1", mode: "exact" });
  await app.setCode("print('hele')");
  await runAndStore(null);
  await app.rpc("answer_attachments", { python: true });
  await openSheet();
  await sheetPython(null).first().waitFor();
  await app.idle();
  assert.equal(await sheet().locator(".d-python").count(), 1, "koden står én gang");
  assert.equal(await sheetPython(null).filter({ hasText: "print('hele')" }).count(), 1);
  await toWork();
});

test("skriving mens byttet av deloppgave venter på lagringen, går ikke tapt", async () => {
  await app.subtask("a");
  await app.setCode("x = 1");
  await app.until(async () => (await stored("a")).text === "x = 1", "x = 1 lagret");
  await page().route("**/rpc", async (route) => {
    if ((route.request().postData() ?? "").includes('"python_set_code"'))
      await new Promise((done) => setTimeout(done, 1500));
    await route.continue();
  });
  await page().locator(".cm-content").click();
  await page().keyboard.press("ControlOrMeta+End");
  await page().keyboard.type("#1");
  // «+» og b), uten å vente på byttet.
  await app.bar().getByRole("button", { name: "Ny deloppgave" }).click();
  await app.pickLetter("b");
  // Byttet venter på lagringen; eleven skriver videre i a) mens det pågår.
  await page().locator(".cm-content").click();
  await page().keyboard.press("ControlOrMeta+End");
  await page().keyboard.type("2");
  await app.until(
    async () => (await app.panel().getAttribute("data-subtask")) === "b",
    "byttet til b",
  );
  await app.until(
    async () => (await stored("a")).text === "x = 1#12",
    "alt som ble skrevet, er lagret",
  );
  await page().unroute("**/rpc");
});

const FIGURES =
  "import matplotlib.pyplot as plt\nimport turtle\nplt.plot([1, 2, 3], [1, 4, 9])\nplt.show()\n" +
  "t = turtle.Turtle()\nt.speed(0)\nfor _ in range(4):\n    t.forward(60)\n    t.left(90)\nprint('tegnet')";
const imagesOf = async (letter) =>
  (await activeTask()).python?.find((p) => p.letter === letter)?.images ?? [];
/** Bildene som vises i et element: alle er ferdig lastet. */
const loaded = (images) =>
  images.evaluateAll((all) => all.map((img) => img.complete && img.naturalWidth > 0));

test("figur og turtle-tegning lagres med kjøringen og vises i besvarelsen og PDF-en", async () => {
  await app.subtask("a");
  await app.setCode(FIGURES);
  await runAndStore("a");
  await app.rpc("answer_attachments", { python: true });
  await app.until(async () => (await imagesOf("a")).length === 2, "to bilder lagret");
  // I den rekkefølgen de ble laget: figuren først, så sluttbildet av turtle-tegningen.
  const images = await imagesOf("a");
  assert.match(images[0].alt, /^Figur 1/);
  assert.match(images[1].alt, /^Figur 2: Skilpaddetegning/);
  assert.ok(images.every((i) => i.width > 0 && i.height > 0));

  await openSheet();
  const shown = sheetPython("a").locator(".d-plots img");
  await shown.first().waitFor();
  await app.until(async () => (await shown.count()) === 2, "begge bildene i besvarelsen");
  await app.until(async () => (await loaded(shown)).every(Boolean), "bildene er lastet");
  assert.deepEqual(await shown.evaluateAll((all) => all.map((img) => img.alt)), [
    images[0].alt,
    images[1].alt,
  ]);

  // Samme bilder i PDF-en, under utskriften.
  const [count, ready] = await pdfPages(async (pages) => {
    const pdf = pages.locator(".d-plots img");
    return [await pdf.count(), (await loaded(pdf)).every(Boolean)];
  });
  assert.equal(count, 2);
  assert.ok(ready, "bildene i PDF-en er lastet");
  await toWork();
  await app.app("Python");

  // Endret kode: bildene står igjen, merket utdatert; ny kjøring uten bilder fjerner dem.
  await app.setCode("print('ingen figurer')");
  await app.until(async () => (await stored("a")).outdated, "utdatert i Rust");
  assert.equal((await imagesOf("a")).length, 2);
  await runAndStore("a");
  await app.until(async () => (await imagesOf("a")).length === 0, "bildene er fjernet");
});

test("bildene hører til bokstaven kjøringen startet på, også etter bytte og lagring", async () => {
  await app.subtask("a");
  await app.setCode("import matplotlib.pyplot as plt\nplt.plot([1, 2])\nplt.show()");
  await runAndStore("a");
  await app.subtask("b");
  await app.setCode("print('bare tekst i b')");
  await runAndStore("b");
  await app.rpc("answer_attachments", { python: true });
  assert.equal((await imagesOf("a")).length, 1);
  assert.equal((await imagesOf("b")).length, 0);
  // Åpnes igjen (motoren leser det den har lagret): fortsatt ett bilde under a).
  const [first] = await imagesOf("a");
  const again = await app.rpc("answer_python_image", {
    source: (await app.rpc("task_list")).active,
    letter: "a",
    id: first.id,
  });
  assert.ok(again.base64.startsWith("iVBOR"));
});

test("en stoppet kjøring lagrer verken utskrift eller bilder", async () => {
  await app.subtask("a");
  await app.setCode("print('først')");
  await runAndStore("a");
  await app.setCode(
    "import matplotlib.pyplot as plt\nplt.plot([1, 2])\nplt.show()\nprint('midt')\nwhile True:\n    pass",
  );
  await app.until(async () => (await stored("a")).outdated, "ny kode lagret");
  await app.run();
  await page().locator(".python-figure").first().waitFor();
  await page().getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  await app.idle();
  // Den gamle kjøringen står, utdatert, uten bilde fra den stoppede.
  assert.equal((await imagesOf("a")).length, 0);
  assert.equal((await stored("a")).outdated, true);
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("a"), ["først"]);
});

const tab = (name) =>
  page()
    .getByRole("tablist", { name: "Oppgave", exact: true })
    .getByRole("tab", { name, exact: true });

test("kjøringen lagres i oppgaven den startet i, også når eleven bytter oppgave mens turtle-bildet lages", async () => {
  await app.subtask("a");
  await app.setCode("print('to')");
  await runAndStore("a");
  await page().getByRole("button", { name: "Ny oppgave", exact: true }).click();
  await app.until(async () => (await tab("Oppgave 2").getAttribute("aria-selected")) === "true");
  await app.app("Python");
  await app.ready();
  await app.subtask("a");
  await app.setCode("print('to')");
  await runAndStore("a");
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("a"), ["to"]);

  // Tilbake i oppgave 1: et turtle-program, og bildet tar tid å lage.
  await tab("Oppgave 1").click();
  await app.until(async () => (await tab("Oppgave 1").getAttribute("aria-selected")) === "true");
  await app.app("Python");
  await app.ready();
  await page().evaluate(() => {
    const toBlob = Reflect.get(HTMLCanvasElement.prototype, "toBlob");
    HTMLCanvasElement.prototype.toBlob = function (...args) {
      setTimeout(() => toBlob.apply(this, args), 1500);
    };
  });
  await app.subtask("a");
  await app.setCode("import turtle\nt = turtle.Turtle()\nt.speed(0)\nt.forward(50)\nprint('en')");
  await app.run();
  await app.finished();
  // Byttet kommer mens bildet lages; det venter på lagringen.
  await tab("Oppgave 2").click();
  await app.until(async () => (await tab("Oppgave 2").getAttribute("aria-selected")) === "true");
  await app.app("Python");
  await app.ready();
  // Oppgave 2 har fortsatt sin egen kjøring, fersk og uten bilder.
  assert.equal((await stored("a")).outdated, false);
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("a"), ["to"]);
  assert.equal((await imagesOf("a")).length, 0);
  // Og oppgave 1 har kjøringen med turtle-bildet.
  await tab("Oppgave 1").click();
  await app.until(async () => (await tab("Oppgave 1").getAttribute("aria-selected")) === "true");
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("a"), ["en"]);
  assert.equal((await imagesOf("a")).length, 1);
  assert.equal((await stored("a")).outdated, false);
});

test("en avvist kjøring merker forrige utdatert i besvarelsen også", async () => {
  await app.subtask("a");
  await app.setCode(
    "import matplotlib.pyplot as plt\nn = int(input('n? '))\nfor i in range(n):\n    plt.figure()\n    plt.plot([1, i + 2])\n    plt.show()\nprint('ferdig', n)",
  );
  await app.run();
  await app.answerField().waitFor();
  await app.answerField().fill("1");
  await app.answerField().press("Enter");
  await app.finished();
  await app.until(async () => (await stored("a")).ran, "lagret utskrift");
  await app.rpc("answer_attachments", { python: true });
  await openSheet();
  const section = sheetPython("a");
  await section.locator(".d-pyrun").waitFor();
  assert.equal(await outdatedMark(section).count(), 0);
  // Kjøringen startes i «Arbeid»: Python-panelet under besvarelsen tar ikke imot noe.
  await toWork();

  // Samme kode, men nå 11 figurer: over grensen. Forrige kjøring er ikke lenger fersk.
  await app.run();
  await app.answerField().waitFor();
  await app.answerField().fill("11");
  await app.answerField().press("Enter");
  await app.finished();
  await openSheet();
  await outdatedMark(section).waitFor();
  assert.equal((await stored("a")).outdated, true);
  assert.equal((await imagesOf("a")).length, 1);
});

test("et bilde som ikke lar seg dekode, stopper verken besvarelsen eller PDF-en", async () => {
  await app.subtask("a");
  await app.setCode("print('tekst')");
  await runAndStore("a");
  // Bare signatur og hode (gyldig for Rust, ikke for nettleseren), og en gyldig PNG etter.
  const head = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAA=";
  const good =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4z8AAAAMBAQDJ/pLvAAAAAElFTkSuQmCC";
  const code = (await stored("a")).text;
  await app.rpc("python_set_run", {
    letter: "a",
    code,
    output: "tekst\n",
    images: [
      { base64: head, alt: "Ødelagt" },
      { base64: good, alt: "Hel" },
    ],
  });
  await app.rpc("answer_attachments", { python: true });
  await openSheet();
  const shown = sheetPython("a");
  await shown.locator(".d-plots img").first().waitFor();
  await shown.getByText("Ødelagt (Bildet kan ikke vises)").waitFor();
  const [text, images] = await pdfPages(async (pages) => [
    (await pages.allInnerTexts()).join("\n"),
    await pages.locator(".d-plots img").count(),
  ]);
  assert.match(text, /Ødelagt \(Bildet kan ikke vises\)/);
  assert.equal(images, 1);
  await toWork();
});

/** Hold turtle-bildene tilbake til `release()` kalles; `window.__made` teller de ferdige. */
async function holdImages(count) {
  await page().evaluate((held) => {
    const toBlob = Reflect.get(HTMLCanvasElement.prototype, "toBlob");
    let calls = 0;
    const waiting = [];
    window.__made = 0;
    window.__release = () => waiting.splice(0).forEach((go) => go());
    HTMLCanvasElement.prototype.toBlob = function (...args) {
      const hold = calls++ < held;
      void new Promise((go) => (hold ? waiting.push(go) : go())).then(() => {
        toBlob.apply(this, args);
        window.__made++;
      });
    };
  }, count);
}

const TURTLE_ASK =
  "import turtle\nt = turtle.Turtle()\nt.speed(0)\nt.forward(50)\nn = input('n? ')\nprint('ferdig', n)";

test("to kjøringer på rad: den eldste lagres ikke sist, selv om bildet hennes tar lengst tid", async () => {
  await app.subtask("a");
  await app.setCode(TURTLE_ASK);
  await holdImages(1);
  for (const answer of ["1", "2"]) {
    await app.run();
    await app.answerField().waitFor();
    await app.answerField().fill(answer);
    await app.answerField().press("Enter");
    await app.finished();
  }
  await page().evaluate(() => window.__release());
  await app.until(async () => (await page().evaluate(() => window.__made)) === 2, "begge bildene");
  await app.until(async () => (await stored("a")).ran, "lagret");
  await app.idle();
  await app.rpc("answer_attachments", { python: true });
  assert.deepEqual(await outputOf("a"), ["n? 2", "ferdig 2"]);
  assert.equal((await stored("a")).outdated, false);
});

test("det eleven skriver mens et bytte venter på lagringen av en kjøring, går ikke tapt", async () => {
  await app.subtask("a");
  await app.setCode("import turtle\nt = turtle.Turtle()\nt.speed(0)\nt.forward(50)\n");
  await page().getByRole("button", { name: "Ny oppgave", exact: true }).click();
  await app.until(async () => (await tab("Oppgave 2").getAttribute("aria-selected")) === "true");
  await tab("Oppgave 1").click();
  await app.until(async () => (await tab("Oppgave 1").getAttribute("aria-selected")) === "true");
  await app.app("Python");
  await app.ready();
  await holdImages(1);
  await app.subtask("a");
  await app.run();
  await app.finished();
  await tab("Oppgave 2").click();
  // Byttet venter på bildet; editoren tar imot tegn til det er ferdig.
  await page().locator(".cm-content").click();
  await page().keyboard.press("ControlOrMeta+End");
  await page().keyboard.type("#skrevet");
  await page().evaluate(() => window.__release());
  await app.until(async () => (await tab("Oppgave 2").getAttribute("aria-selected")) === "true");
  await tab("Oppgave 1").click();
  await app.until(async () => (await tab("Oppgave 1").getAttribute("aria-selected")) === "true");
  assert.match((await stored("a")).text, /#skrevet$/);
});

// -- Baren over flaten (D343) --------------------------------------------------------------------

const bar = () => app.bar();
const tabLetters = async () =>
  bar()
    .locator('[role="tab"]')
    .evaluateAll((tabs) => tabs.map((tab) => tab.dataset.letter));
const letterItem = (letter) => page().locator(`.bokstavliste .menyvalg[data-letter="${letter}"]`);
const editorText = () => page().locator(".cm-content").innerText();

test("baren: «Gjør til deloppgave» flytter koden til d), så faner, «+» og bytte", async () => {
  // Det første programmet har ingen bokstav: bare knappen, ingen faner og ingen «+».
  await bar().getByRole("button", { name: "Gjør til deloppgave" }).waitFor();
  assert.equal(await bar().getByRole("button", { name: "Ny deloppgave" }).count(), 0);
  await app.setCode("print('min kode')");
  await app.until(async () => (await stored(null)).text !== "", "koden er lagret");
  await bar().getByRole("button", { name: "Gjør til deloppgave" }).click();
  // d) kan velges selv om d) ikke finnes i CAS.
  await letterItem("d").click();
  await app.panel().and(page().locator('[data-subtask="d"]')).waitFor();
  assert.equal((await stored("d")).text, "print('min kode')");
  assert.equal((await stored(null)).text, "");
  assert.match(await editorText(), /min kode/);
  // Ett program: én fane med ▾, «Deloppgaver:» og «+».
  assert.deepEqual(await tabLetters(), ["d"]);
  await bar().getByText("Deloppgaver:").waitFor();
  assert.equal(await app.tab("d").getAttribute("aria-haspopup"), "menu");

  // «+» krever bokstav først; d) er grå.
  await bar().getByRole("button", { name: "Ny deloppgave" }).click();
  assert.equal(await letterItem("d").getAttribute("aria-disabled"), "true");
  assert.equal(
    await page().locator(".bokstavliste .menyvalg.er-aktiv").getAttribute("data-letter"),
    "e",
  );
  await letterItem("b").click();
  await app.panel().and(page().locator('[data-subtask="b"]')).waitFor();
  assert.equal((await editorText()).trim(), "");
  await app.setCode("print('b')");
  await app.until(async () => (await stored("b")).text === "print('b')", "b lagret");
  await app.subtask("f");
  await app.setCode("print('f')");
  await app.until(async () => (await stored("f")).text === "print('f')", "f lagret");
  assert.deepEqual(await tabLetters(), ["b", "d", "f"]);

  // Klikk på en annen fane bytter program; bare den valgte har ▾.
  await app.tab("d").click();
  await app.panel().and(page().locator('[data-subtask="d"]')).waitFor();
  assert.match(await editorText(), /min kode/);
  assert.equal(await app.tab("b").getAttribute("aria-haspopup"), null);
  assert.equal(await app.tab("d").getAttribute("aria-selected"), "true");
});

test("baren: ▾ på den valgte fanen bytter bokstav; «Ingen deloppgave» bare for det eneste programmet", async () => {
  await app.setCode("print('x')");
  await app.until(async () => (await stored(null)).text !== "", "koden er lagret");
  await bar().getByRole("button", { name: "Gjør til deloppgave" }).click();
  await letterItem("a").click();
  await app.tab("a").waitFor();
  // Det eneste programmet: lista har «Ingen deloppgave», og a) er valgt.
  await app.tab("a").click();
  assert.equal(await letterItem("a").getAttribute("aria-checked"), "true");
  await page().locator(".bokstavliste").getByText("Ingen deloppgave").waitFor();
  assert.equal(await page().locator(".bokstavliste").getByText("Slett").count(), 0);
  await letterItem("c").click();
  await app.panel().and(page().locator('[data-subtask="c"]')).waitFor();
  assert.equal((await stored("c")).text, "print('x')");
  assert.equal((await stored("a")).text, "");
  // Med to programmer har lista ingen «Ingen deloppgave», og den andre bokstaven er grå.
  await app.subtask("e");
  await app.setCode("print('e')");
  await app.until(async () => (await stored("e")).text !== "", "e lagret");
  await app.tab("e").click();
  assert.equal(await page().locator(".bokstavliste").getByText("Ingen deloppgave").count(), 0);
  assert.equal(await letterItem("c").getAttribute("aria-disabled"), "true");
  await page().keyboard.press("Escape");
  // Tilbake til ett program og «Ingen deloppgave»: knappen kommer igjen.
  await app.tab("c").click();
  await app.panel().and(page().locator('[data-subtask="c"]')).waitFor();
  await page().locator(".python-menu .ikonknapp").click();
  await page().getByRole("menuitem", { name: "Slett programmet" }).click();
  await app.panel().and(page().locator('[data-subtask="e"]')).waitFor();
  await app.tab("e").click();
  await page().locator(".bokstavliste").getByText("Ingen deloppgave").click();
  await bar().getByRole("button", { name: "Gjør til deloppgave" }).waitFor();
  assert.equal((await stored(null)).text, "print('e')");
});

test("«Slett programmet» nederst i ⋯-menyen, med «Angre» i meldingen", async () => {
  await app.subtask("b");
  await app.setCode("print('b')");
  await runAndStore("b");
  await app.subtask("d");
  await app.setCode("x = 1\nprint('d')");
  await app.until(async () => (await stored("d")).text !== "", "d lagret");
  await app.tab("b").click();
  await app.panel().and(page().locator('[data-subtask="b"]')).waitFor();
  // Statuslinja viser markøren i b), ikke den i d) (linje 2).
  assert.match(await page().locator(".python-position").innerText(), /Linje 1,/);
  await page().locator(".python-menu .ikonknapp").click();
  const items = page().locator(".python-menu-panel .menyvalg");
  assert.equal(await items.last().innerText(), "Slett programmet");
  await items.last().click();
  const toast = page().locator(".toast").filter({ hasText: "Programmet i b) er slettet." });
  await toast.waitFor();
  await app.panel().and(page().locator('[data-subtask="d"]')).waitFor();
  assert.deepEqual(await tabLetters(), ["d"]);
  assert.equal((await stored("b")).text, "");
  await toast.getByRole("button", { name: "Angre" }).click();
  await app.panel().and(page().locator('[data-subtask="b"]')).waitFor();
  assert.deepEqual(await tabLetters(), ["b", "d"]);
  assert.equal((await stored("b")).text, "print('b')");
  assert.equal((await stored("b")).ran, true);
  assert.match(await editorText(), /print\('b'\)/);
});

// Angre som avvises, lukker ikke tilbudet: motoren beholder programmet, og når eleven har ryddet,
// virker «Angre» i den nye meldingen (Codex-funn F1 i feilrunden S3).
test("«Angre» som avvises, kan prøves igjen", async () => {
  await app.subtask("b");
  await app.setCode("print('b')");
  await app.until(async () => (await stored("b")).text === "print('b')", "b lagret");
  await app.subtask("d");
  await app.setCode("print('d')");
  await app.until(async () => (await stored("d")).text === "print('d')", "d lagret");
  await app.tab("b").click();
  await app.panel().and(page().locator('[data-subtask="b"]')).waitFor();
  await page().locator(".python-menu .ikonknapp").click();
  await page().locator(".python-menu-panel .menyvalg").last().click();
  const deleted = page().locator(".toast").filter({ hasText: "Programmet i b) er slettet." });
  await deleted.waitFor();
  // Et program uten deloppgave ved siden av b) fantes ikke ved slettingen: angre avvises.
  await app.rpc("python_set_code", { letter: null, text: "print('løs')" });
  await deleted.getByRole("button", { name: "Angre" }).click();
  const refused = page().locator(".toast").filter({ hasText: "kan ikke gis tilbake" });
  await refused.waitFor();
  assert.equal((await stored("b")).text, "");
  // Tom kode fjerner programmet uten å bli «slettet» (det ville tatt plassen til b).
  await app.rpc("python_set_code", { letter: null, text: "" });
  await refused.getByRole("button", { name: "Angre" }).click();
  await app.until(async () => (await stored("b")).text === "print('b')", "b tilbake");
});

// Angre mens et annet program venter på input(): programmet kommer tilbake, og kjøringen går videre.
test("«Angre» mens et annet program kjører, gir programmet tilbake", async () => {
  await app.subtask("b");
  await app.setCode("print('b')");
  await app.until(async () => (await stored("b")).text === "print('b')", "b lagret");
  await app.subtask("d");
  await app.setCode(ASK);
  await app.until(async () => (await stored("d")).text === ASK, "d lagret");
  await app.tab("b").click();
  await app.panel().and(page().locator('[data-subtask="b"]')).waitFor();
  await page().locator(".python-menu .ikonknapp").click();
  await page().locator(".python-menu-panel .menyvalg").last().click();
  const toast = page().locator(".toast").filter({ hasText: "Programmet i b) er slettet." });
  await toast.waitFor();
  await app.panel().and(page().locator('[data-subtask="d"]')).waitFor();
  await app.run();
  await app.answerField().waitFor({ timeout: 120_000 });
  await toast.getByRole("button", { name: "Angre" }).click();
  await app.until(async () => (await stored("b")).text === "print('b')", "b tilbake");
  await app.until(async () => (await tabLetters()).join() === "b,d", "fanen b) tilbake");
  // Panelet blir stående på kjøringen i d).
  assert.equal(await app.panel().getAttribute("data-subtask"), "d");
  await app.answerField().fill("7");
  await app.answerField().press("Enter");
  await app.finished();
  await app.until(async () => (await stored("d")).ran, "kjøringen i d) lagret");
});

// T28: koden uten deloppgave står ved siden av andre programmer (fra før): advarsel før flytting.
test("koden uten deloppgave ved siden av andre programmer: advarsel før den flyttes", async () => {
  await app.rpc("python_set_code", { letter: "b", text: "print('b')" });
  await app.rpc("python_set_code", { letter: null, text: "print('løs')" });
  // Panelet bygges opp på nytt og viser programmet uten deloppgave først, med egen fane.
  await page().reload();
  await app.idle();
  await app.app("Python");
  await app.ready();
  assert.deepEqual(await tabLetters(), ["", "b"]);
  assert.match(await editorText(), /løs/);
  await app.tab("").click();
  await letterItem("a").click();
  const dialog = page().locator("dialog").filter({ hasText: "Flytte koden til a)?" });
  await dialog.waitFor();
  assert.match(await dialog.innerText(), /Deloppgave b\) har alt Python-kode/);
  await dialog.getByRole("button", { name: "Avbryt" }).click();
  assert.equal((await stored(null)).text, "print('løs')");
  await app.tab("").click();
  await letterItem("a").click();
  await dialog.getByRole("button", { name: "Flytt" }).click();
  await app.panel().and(page().locator('[data-subtask="a"]')).waitFor();
  assert.deepEqual(await tabLetters(), ["a", "b"]);
  assert.equal((await stored("a")).text, "print('løs')");
  assert.equal((await stored(null)).text, "");
});

test("#86: et program med bokstav står i besvarelsen og PDF-en uten avkrysningen, og mangler ikke svar", async () => {
  await app.subtask("a");
  await app.setCode("print(7*6)");
  await runAndStore("a");
  await openSheet();
  const a = sheetPython("a");
  await a.getByText("print(7*6)").waitFor();
  assert.match(await a.innerText(), /42/);
  // Bare programmet uten bokstav følger avkrysningen; her finnes ikke det, så den vises ikke.
  assert.equal(
    await sheet().getByRole("checkbox", { name: "Python-kode", exact: true }).count(),
    0,
  );
  assert.equal(await a.locator(".answer-missing").count(), 0);
  assert.equal(await sheet().locator(".delivery-missing").count(), 0);
  assert.equal((await activeTask()).attachPython, false);
  const text = (await pdfPages((pages) => pages.allInnerTexts())).join("\n");
  assert.match(text, /print\(7\*6\)/);
  assert.match(text, /42/);
  assert.doesNotMatch(text, /ikke besvart/);
});
