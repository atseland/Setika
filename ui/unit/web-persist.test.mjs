// Lagringen per fane i webappen (ui/src/web/persist.ts): når en kopi beholdes, tilbys og slettes.
// En «side» er en ny instans av modulen. Faner i samme nettleser deler IndexedDB, localStorage og
// låser; sessionStorage følger fanen.
import assert from "node:assert/strict";
import { IDBFactory, IDBObjectStore } from "fake-indexeddb";
import { afterEach, beforeEach, describe, it, vi } from "vitest";

/** `localStorage`/`sessionStorage`: nøklene er egne egenskaper, som i nettleseren. */
const storage = (quota = { full: false }) =>
  Object.create({
    getItem(key) {
      return Object.hasOwn(this, key) ? this[key] : null;
    },
    setItem(key, value) {
      const old = this.getItem(key);
      if (quota.full && (old === null || String(value).length > old.length))
        throw new DOMException("fullt", "QuotaExceededError");
      this[key] = String(value);
    },
    removeItem(key) {
      delete this[key];
    },
  });

const HOUR = 60 * 60 * 1000;
let locks;
let quota;
let later;

beforeEach(() => {
  const held = new Set();
  locks = {
    held,
    async request(name, options, callback) {
      if (held.has(name)) {
        if (options.ifAvailable) return callback(null);
        throw new DOMException("opptatt", "TimeoutError");
      }
      held.add(name);
      try {
        return await callback({ name });
      } finally {
        held.delete(name);
      }
    },
  };
  quota = { full: false };
  later = 0;
  const now = Date.now.bind(Date);
  vi.spyOn(Date, "now").mockImplementation(() => now() + later);
  vi.spyOn(console, "warn").mockImplementation(() => {});
  vi.stubGlobal("indexedDB", new IDBFactory());
  vi.stubGlobal("localStorage", storage(quota));
  vi.stubGlobal("navigator", { locks });
  vi.stubGlobal("setInterval", () => 0);
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

/**
 * Last siden i en fane: `session` er fanens sessionStorage, `type` hvordan siden ble nådd og
 * `length` historikkens lengde. `from` er adressen fanen kom fra (Navigation API): `undefined` når
 * nettleseren mangler API-et, `null` når den ikke sier det.
 */
async function load({
  session = storage(),
  type = "navigate",
  wasDiscarded = false,
  length = 1,
  from,
  opener = false,
  name = "",
  profile = null,
} = {}) {
  vi.resetModules();
  const listeners = {};
  const own = new Set();
  vi.stubGlobal("sessionStorage", session);
  vi.stubGlobal("history", { length });
  vi.stubGlobal("location", { pathname: "/" });
  vi.stubGlobal(
    "navigation",
    from === undefined ? undefined : { activation: { from: from && { url: from } } },
  );
  vi.stubGlobal("document", { wasDiscarded });
  const window = { opener: opener ? {} : null, name };
  vi.stubGlobal("window", window);
  vi.stubGlobal("addEventListener", (event, listener) => (listeners[event] = listener));
  vi.spyOn(performance, "getEntriesByType").mockReturnValue([{ type }]);
  const before = new Set(locks.held);
  const persist = await import("../src/web/persist.ts");
  const opened = await persist.openTab(profile);
  const mine = `setika-tab-${opened.tab}`;
  if (!before.has(mine)) own.add(mine);
  /** Siden er borte uten `pagehide` (krasj): låsene slippes. */
  const crash = async () => {
    for (const name of own) locks.held.delete(name);
    await settle();
  };
  return {
    ...persist,
    ...opened,
    session,
    window,
    crash,
    /** Siden legges i hurtigbufferen (Safari): ingen markør, og låsen slippes. */
    cache: async () => {
      listeners.pagehide({ persisted: true });
      await crash();
    },
    /** Siden hentes fram fra hurtigbufferen. */
    show: () => listeners.pageshow({ persisted: true }),
    /** Fanen lukkes eller forlates: `pagehide`, så er siden borte. */
    close: async () => {
      listeners.pagehide({ persisted: false });
      await crash();
    },
  };
}

/** La skrivinger og slippte låser bli ferdige. */
const settle = () => new Promise((done) => setTimeout(done, 20));

const copy = (text, dirty = true) => ({
  document: new TextEncoder().encode(text),
  settings: "{}",
  extras: "{}",
  title: text,
  dirty,
  active: 0,
});

/** En side med en ulagret kopi med innholdet `text`. */
async function working(text, options) {
  const page = await load(options);
  page.storeCopy(page.tab, copy(text));
  await settle();
  return page;
}

/** Endre kopien under `key` i lageret, som om den var `bytes` stor. */
const pretendSize = (key, bytes) =>
  new Promise((done) => {
    const opening = indexedDB.open("setika-web");
    opening.onsuccess = () => {
      const objects = opening.result.transaction("copies", "readwrite").objectStore("copies");
      const found = objects.get(key);
      found.onsuccess = () => {
        const put = objects.put({ ...found.result, bytes });
        put.onsuccess = () => {
          opening.result.close();
          done();
        };
      };
    };
  });

/** sessionStorage slik `window.open` gir den videre til den nye fanen. */
const inherit = (session) => Object.assign(storage(), { ...session });

/** Titlene på kopiene i lageret. */
const titles = () =>
  new Promise((done) => {
    const opening = indexedDB.open("setika-web");
    opening.onsuccess = () => {
      const all = opening.result.transaction("copies").objectStore("copies").getAll();
      all.onsuccess = () => {
        opening.result.close();
        done(all.result.map((record) => record.copy.title));
      };
    };
  });

describe("lukket fane og omlasting", () => {
  it("en omlasting tar kopien tilbake", async () => {
    const first = await working("a");
    await first.close();
    const again = await load({ session: first.session, type: "reload" });
    assert.deepEqual(
      again.resumed.map((record) => record.copy.title),
      ["a"],
    );
  });

  it("en lukket fane som åpnes igjen, viser ingenting, og kopien slettes", async () => {
    for (const [type, after] of [
      ["back_forward", 0],
      ["navigate", HOUR],
    ]) {
      const first = await working(type);
      await first.close();
      later += after;
      const again = await load({ session: first.session, type });
      assert.deepEqual(again.resumed, [], type);
      assert.deepEqual(again.orphans, [], type);
      assert.deepEqual(await titles(), [], type);
    }
  });

  // Safe Exam Browser (`load(url)`) og Enter i adressefeltet melder `navigate`.
  it("samme adresse lastet på nytt i fanen tar kopien tilbake", async () => {
    for (const length of [1, 2]) {
      const first = await working(`${length}`);
      await first.close();
      const again = await load({ session: first.session, length });
      assert.deepEqual(
        again.resumed.map((record) => record.copy.title),
        [`${length}`],
      );
      await again.close();
    }
  });

  it("til en annen side og tilbake er ingen ny lasting av samme adresse", async () => {
    const first = await working("a");
    await first.close();
    const again = await load({ session: first.session, length: 3 });
    assert.deepEqual(again.resumed, []);
    assert.deepEqual(await titles(), []);
  });

  // Etter «tilbake» kapper nettleseren historikken foran, så lengden kan stå stille (#28).
  it("kom fanen fra en annen side, slettes kopien også når historikken ikke har vokst", async () => {
    const first = await working("a");
    await first.close();
    const again = await load({ session: first.session, from: "http://x.test/annen" });
    assert.deepEqual(again.resumed, []);
    assert.deepEqual(await titles(), []);
  });

  // Safari legger siden i hurtigbufferen, og da står markøren som «lever» (#28).
  it("en side i hurtigbufferen er forlatt, ikke krasjet", async () => {
    for (const how of [{ from: "http://x.test/annen" }, { from: null, length: 3 }]) {
      const first = await working("a");
      await first.cache();
      const again = await load({ session: first.session, ...how });
      assert.deepEqual(again.resumed, []);
      assert.deepEqual(await titles(), []);
      await again.close();
    }
  });

  it("krasjer siden etter at den kom tilbake fra hurtigbufferen, beholdes kopien", async () => {
    const first = await working("a");
    await first.cache();
    first.show();
    await first.crash();
    const again = await load({ session: first.session, length: 3 });
    assert.equal(again.resumed.length, 1);
  });

  // Safari: skrivingen som var i gang da siden ble forlatt, blir ferdig etterpå.
  it("en kopi som blir ferdig skrevet etter at siden ble forlatt, er fortsatt forlatt", async () => {
    const first = await load();
    first.storeCopy(first.tab, copy("a"));
    await first.cache();
    assert.deepEqual(await titles(), ["a"]);
    later = 1000;
    const again = await load({ session: first.session, length: 3 });
    assert.deepEqual(again.resumed, []);
    assert.deepEqual(await titles(), []);
  });

  // `setika.left` fra forrige gang står igjen, eller kommer tilbake når nettleseren gjenoppretter
  // `sessionStorage` fra før krasjet: da er den ikke bevis for at eleven forlot siden.
  it("krasjer siden, og en gammel setika.left står der, beholdes kopien", async () => {
    const cases = {
      "uten tidspunkt": async (page) => {
        page.session.setItem("setika.left", "1 /");
        return page;
      },
      "fra før siste endring": async (page) => {
        await page.close();
        const old = page.session.getItem("setika.left");
        later += 1000;
        const back = await load({ session: page.session, type: "reload" });
        later += 1000;
        back.storeCopy(back.tab, copy("a"));
        await settle();
        back.session.setItem("setika.left", old);
        return back;
      },
      "fra før omlastingen, uten endringer etter den": async (page) => {
        await page.close();
        const old = page.session.getItem("setika.left");
        later += 1000;
        const back = await load({ session: page.session, type: "reload" });
        back.session.setItem("setika.left", old);
        return back;
      },
    };
    for (const [name, prepare] of Object.entries(cases)) {
      const page = await prepare(await working("a"));
      await page.crash();
      const again = await load({ session: page.session, length: 3 });
      assert.deepEqual(
        again.resumed.map((record) => record.copy.title),
        ["a"],
        name,
      );
      again.replacedCopy(again.tab);
      await settle();
      await again.crash();
    }
  });

  it("kom fanen fra samme side, eller sier nettleseren det ikke, beholdes kopien", async () => {
    for (const from of ["http://x.test/", "http://x.test/#a", null]) {
      const first = await working("a");
      await first.close();
      const again = await load({ session: first.session, from });
      assert.equal(again.resumed.length, 1, String(from));
      await again.close();
    }
  });

  // H8: SEB tømmer sessionStorage, men ikke IndexedDB, mellom to elever.
  it.each([
    ["window.SafeExamBrowser", () => vi.stubGlobal("SafeExamBrowser", {})],
    [
      "bare user agent (gammel WebView)",
      () => vi.stubGlobal("navigator", { locks, userAgent: "Mozilla/5.0 SEB/3.7" }),
    ],
  ])("under Safe Exam Browser tilbys ingen andre faners kopier: %s", async (_, asSeb) => {
    await (await working("a")).crash();
    asSeb();
    const page = await load();
    assert.deepEqual([page.orphans, page.removed], [[], 0]);
    assert.deepEqual(await titles(), ["a"]);
  });

  it("markøren står til kopien er slettet, så en sletting som feiler, ikke gir et «krasj»", async () => {
    const first = await working("a");
    await first.close();
    later = HOUR;
    const failing = vi.spyOn(IDBObjectStore.prototype, "delete").mockImplementation(function () {
      this.transaction.abort();
    });
    const second = await load();
    assert.deepEqual(second.orphans, []);
    assert.deepEqual(await titles(), ["a"]);
    await second.close();
    failing.mockRestore();
    const third = await load();
    assert.deepEqual(third.orphans, [], "fortsatt lukket, ikke krasjet");
    assert.deepEqual(await titles(), []);
  });

  it("fullt localStorage: lukkingen merkes likevel, og arbeidet tilbys ikke", async () => {
    const first = await working("a");
    quota.full = true;
    await first.close();
    quota.full = false;
    later = HOUR;
    const second = await load();
    assert.deepEqual(second.orphans, []);
    assert.deepEqual(await titles(), []);
  });

  it("kan markøren ikke skrives ved oppstart, huskes ingenting", async () => {
    quota.full = true;
    await assert.rejects(load(), /tab-marker-unwritable/);
  });
});

describe("kopier fra krasj", () => {
  it("tilbys også i neste nye fane til noen har tatt hånd om dem («Ikke nå»)", async () => {
    await (await working("a")).crash();
    assert.equal((await load()).orphans.length, 1);
    assert.equal((await load()).orphans.length, 1);
  });

  // Q41 (brukerens valg): en dag.
  it("tilbyr en kopi i en dag, og sletter den etterpå", async () => {
    await (await working("a")).crash();
    later = 23 * HOUR;
    const second = await load();
    assert.equal(second.orphans.length, 1);
    later = 25 * HOUR;
    const third = await load();
    assert.deepEqual([third.orphans, third.removed], [[], 1]);
    assert.deepEqual(await titles(), []);
  });

  it("en gjenoppretting som ikke får skrevet, lar kopien bli tilbudt", async () => {
    await (await working("a")).crash();
    const second = await load();
    const [orphan] = second.orphans;
    const full = vi.spyOn(IDBObjectStore.prototype, "put").mockImplementation(function () {
      this.transaction.abort();
    });
    await assert.rejects(second.adoptCopy(second.tab, orphan));
    assert.deepEqual(await titles(), ["a"]);
    full.mockRestore();
    assert.equal((await load()).orphans.length, 1);
  });

  it("en lagret kopi tilbys ikke, men slettes først når den er for gammel", async () => {
    const first = await load();
    first.storeCopy(first.tab, copy("lagret", false));
    await settle();
    await first.crash();
    assert.deepEqual((await load()).orphans, []);
    assert.deepEqual(await titles(), ["lagret"]);
    later = 25 * HOUR;
    assert.equal((await load()).removed, 0, "ingenting å si fra om");
    assert.deepEqual(await titles(), []);
  });
});

// F11: nettleseren legger bort en fane for å spare minne (Memory Saver): ingen `pagehide`, og låsen
// slippes, så den ser ut som krasjet for de andre. Fanen kommer tilbake og skal ha arbeidet sitt.
describe("fane lagt bort av nettleseren", () => {
  const answers = {
    Gjenopprett: (other, orphan) => other.adoptCopy(other.tab, orphan),
    Forkast: (other, orphan) => other.hideCopy(orphan),
    "ikke svart ennå": () => {},
  };

  for (const [answer, choose] of Object.entries(answers)) {
    it(`har arbeidet når den kommer tilbake, også etter «${answer}» i en annen fane`, async () => {
      const first = await working("a");
      await first.crash();
      const other = await load();
      await choose(other, other.orphans[0]);
      const back = await load({ session: first.session, wasDiscarded: true });
      assert.equal(back.tab, first.tab);
      assert.deepEqual(
        back.resumed.map((record) => record.copy.title),
        ["a"],
      );
    });
  }

  it("tilbys ikke igjen etter «Forkast», men igjen om den kommer tilbake og så krasjer", async () => {
    const first = await working("a");
    await first.crash();
    const other = await load();
    other.hideCopy(other.orphans[0]);
    assert.deepEqual((await load()).orphans, []);
    // Tilbake uten `wasDiscarded` (andre nettlesere): samme fane-id er nok.
    const back = await load({ session: first.session });
    assert.equal(back.resumed.length, 1);
    await back.crash();
    assert.equal((await load()).orphans.length, 1);
  });
});

// E86 (1): en fane åpnet med `window.open` arver `sessionStorage`, men er en ny fane.
describe("fane åpnet med window.open", () => {
  it("tar ikke over kopien til fanen som åpnet den, også når den lastes på nytt", async () => {
    const first = await working("a");
    const inherited = inherit(first.session);
    // Fanen som åpnet den, er midt i en omlasting: låsen er ledig, og markøren er fersk.
    await first.close();
    const opened = await load({ session: inherited, opener: true });
    assert.notEqual(opened.tab, first.tab);
    assert.deepEqual(opened.resumed, []);
    const back = await load({ session: first.session, type: "reload", name: first.window.name });
    assert.equal(back.tab, first.tab);
    assert.deepEqual(
      back.resumed.map((record) => record.copy.title),
      ["a"],
    );
  });

  it("tar sin egen kopi tilbake ved omlasting", async () => {
    const opened = await load({ session: storage(), opener: true });
    opened.storeCopy(opened.tab, copy("b"));
    await settle();
    await opened.close();
    const again = await load({
      session: opened.session,
      opener: true,
      type: "reload",
      name: opened.window.name,
    });
    assert.equal(again.tab, opened.tab);
    assert.deepEqual(
      again.resumed.map((record) => record.copy.title),
      ["b"],
    );
  });
});

// E86 (2): etter Ny eller Åpne er kopien i lageret av dokumentet eleven la bort til den nye er skrevet.
describe("Ny eller Åpne like før omlasting", () => {
  it("henter ikke fram det forrige dokumentet før kopien av det nye er tatt", async () => {
    const first = await working("a");
    first.replacedCopy(first.tab);
    await first.close();
    const again = await load({ session: first.session, type: "reload" });
    assert.deepEqual(again.resumed, []);
    assert.deepEqual(await titles(), []);
  });

  it("heller ikke etter et krasj", async () => {
    const first = await working("a");
    first.replacedCopy(first.tab);
    await first.crash();
    const again = await load({ session: first.session, type: "reload" });
    assert.deepEqual(again.resumed, []);
  });

  it("tar det nye dokumentet tilbake når kopien av det er skrevet, og redningskopien står", async () => {
    const first = await working("a");
    first.storeCopy(first.tab, copy("redning"), true);
    first.replacedCopy(first.tab);
    first.storeCopy(first.tab, copy("b"));
    await settle();
    await first.close();
    const again = await load({ session: first.session, type: "reload" });
    assert.deepEqual(again.resumed.map((record) => record.copy.title).sort(), ["b", "redning"]);
  });

  it("tar det nye dokumentet tilbake også når klokka ikke har gått (grov tidsoppløsning)", async () => {
    const now = vi.spyOn(performance, "now").mockReturnValue(1000);
    try {
      const first = await working("a");
      first.replacedCopy(first.tab);
      first.storeCopy(first.tab, copy("b"));
      await settle();
      await first.close();
      const again = await load({ session: first.session, type: "reload" });
      assert.deepEqual(
        again.resumed.map((record) => record.copy.title),
        ["b"],
      );
    } finally {
      now.mockRestore();
    }
  });

  it("en gjenopprettet kopi er ikke av det gamle dokumentet", async () => {
    const lost = await working("forlatt");
    await lost.crash();
    const first = await working("a");
    first.replacedCopy(first.tab);
    await first.adoptCopy(first.tab, first.orphans[0]);
    await first.close();
    const again = await load({ session: first.session, type: "reload" });
    assert.deepEqual(
      again.resumed.map((record) => record.copy.title),
      ["forlatt"],
    );
  });
});

// E89: skjulte kopier (forkastet eller gjenopprettet) slettes når lageret blir for stort.
describe("plass i lageret", () => {
  // Rettingsrunden (F2): en skjult kopi kan være arbeidet til en fane nettleseren har lagt bort.
  // Plassen sletter derfor aldri en kopi; bare alderen gjør det.
  const choices = {
    Forkast: (other, orphan) => other.hideCopy(orphan),
    Gjenopprett: (other, orphan) => other.adoptCopy(other.tab, orphan),
  };
  for (const [answer, choose] of Object.entries(choices)) {
    it(`en bortlagt fane har arbeidet over grensen, også etter «${answer}» i en annen fane`, async () => {
      const first = await working("bortlagt");
      await first.crash();
      await pretendSize(first.tab, 200 * 1024 * 1024);
      const other = await load();
      await choose(other, other.orphans[0]);
      await load();
      const back = await load({ session: first.session, wasDiscarded: true });
      assert.deepEqual(
        back.resumed.map((record) => record.copy.title),
        ["bortlagt"],
      );
    });
  }
});

// Eksamensprofilen (KR11, PLs rettingsrunde R3 og R4).
const examCopy = (text, candidate = "1234") => ({
  ...copy(text),
  exam: { profile: "matematikk", candidate },
});

describe("eksamensprofil", () => {
  it("tar ikke opp arbeid fra uten profil i samme fane, og lar det ligge til en fane uten profil", async () => {
    const plain = await working("vanlig");
    await plain.close();
    const exam = await load({ session: plain.session, type: "reload", profile: "matematikk" });
    assert.deepEqual(exam.resumed, []);
    assert.notEqual(exam.tab, plain.tab, "ny lagringsøkt");
    assert.deepEqual(exam.exam, [], "en kopi uten profil tilbys aldri i profilen");
    assert.deepEqual(await titles(), ["vanlig"], "det vanlige arbeidet er ikke slettet");
    await exam.close();
    const after = await load();
    assert.deepEqual(
      after.orphans.map((record) => record.copy.title),
      ["vanlig"],
    );
  });

  it("tar ikke opp arbeid fra en annen profil i samme fane", async () => {
    const first = await load({ profile: "matematikk-uten-steg" });
    first.storeCopy(first.tab, {
      ...copy("steg"),
      exam: { profile: "matematikk-uten-steg", candidate: "1" },
    });
    await settle();
    await first.close();
    const other = await load({ session: first.session, type: "reload", profile: "matematikk" });
    assert.deepEqual(other.resumed, []);
  });

  it("sletter en utløpt eksamenskopi selv om fanen har en nyere", async () => {
    const first = await load({ profile: "matematikk" });
    first.storeCopy(first.tab, examCopy("gammel"), true);
    await settle();
    later = 13 * HOUR;
    first.storeCopy(first.tab, examCopy("ny"));
    await settle();
    await first.crash();
    const second = await load({ profile: "matematikk" });
    assert.deepEqual(
      second.exam.map((record) => record.copy.title),
      ["ny"],
    );
    assert.deepEqual(await titles(), ["ny"]);
  });

  it("en eksamenskopi tilbys bare når 0 ≤ alder < 12 t", async () => {
    const { examCopyFresh } = await load();
    const now = 1_000_000_000;
    const at = (savedAt) => examCopyFresh({ savedAt, copy: examCopy("x") }, now);
    assert.equal(at(now), true);
    assert.equal(at(now - 11 * HOUR), true);
    assert.equal(at(now - 12 * HOUR), false);
    assert.equal(at(now + HOUR), false, "klokka stilt tilbake");
  });
});
