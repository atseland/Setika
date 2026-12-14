// LP kjører bare faste testprogrammer. Node har ikke nettleserens sandkasse.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { loadPyodide } from "pyodide";

import { help, needsBrowser, programs } from "../e2e/python-examples.mjs";
let py;
const errors = [];
const output = [];
before(async () => {
  const indexURL = fileURLToPath(new URL("../public/pyodide/", import.meta.url));
  py = await loadPyodide({
    indexURL,
    stderr: (line) => errors.push(line),
    stdout: (line) => output.push(line),
  });
  await py.loadPackage(["numpy", "scipy"]);
  py.FS.mkdirTree("/skolepy");
  py.FS.writeFile(
    "/skolepy/_skolepy.py",
    await readFile(new URL("../src/python/skolepy.py", import.meta.url)),
  );
  py.runPython("import sys; sys.path.insert(0, '/skolepy'); import _skolepy");
  const dir = py.runPython("_skolepy.WORKDIR");
  py.FS.mkdirTree(dir);
  py.FS.chdir(dir);
});

function run(code) {
  output.length = 0;
  errors.length = 0;
  py.globals.set("source", code);
  return JSON.parse(py.runPython('_skolepy.run(source, ["hjelper"])'));
}

test("Stopp mens Python klargjør modulene avbryter før elevkoden", () => {
  py.runPython(`
import importlib
_original = importlib.invalidate_caches
def _stop():
    raise KeyboardInterrupt
importlib.invalidate_caches = _stop
`);
  try {
    assert.deepEqual(run('print("skal ikke kjøres")'), {
      interrupted: true,
      stoppedAt: null,
      error: null,
    });
    assert.deepEqual(output, []);
  } finally {
    py.runPython("importlib.invalidate_caches = _original");
  }
  assert.equal(run("print(42)").error, null);
  assert.deepEqual(output, ["42"]);
});

test("nytt navnerom per kjøring, NumPy fra appens pakker", () => {
  assert.equal(run("import numpy as np\na = np.arange(4)\nprint(a.sum())").error, null);
  assert.deepEqual(output, ["6"]);
  assert.equal(run("print(a)").error.kind, "NameError");
});
test("nye modulverdier og filer i arbeidsmappen", () => {
  for (const value of ["7", "123"]) {
    py.FS.writeFile("hjelper.py", `n = ${value}`);
    assert.equal(
      run('import hjelper\nwith open("svar.txt","w") as fil:\n    print(hjelper.n, file=fil)')
        .error,
      null,
    );
    assert.equal(py.FS.readFile("svar.txt", { encoding: "utf8" }), value + "\n");
  }
});
test("feil og avbrudd peker på riktig elevlinje", () => {
  assert.equal(run("x = 1\nprint(").error.line, 2);
  const error = run("x = 1\nx / 0").error;
  assert.equal(error.kind, "ZeroDivisionError");
  assert.equal(error.line, 2);
  assert.deepEqual(run("raise KeyboardInterrupt"), {
    interrupted: true,
    stoppedAt: 1,
    error: null,
  });
  assert.equal(run('print("ok")').error, null);
  assert.deepEqual(output, ["ok"]);
});

test("feilkortet kjenner igjen reelle Python-feil på bokmål", async () => {
  const { explain } = await import("../src/components/python/pythonErrors.ts");
  const nb = JSON.parse(await readFile(new URL("../src/i18n/nb.json", import.meta.url), "utf8"));
  for (const [source, title] of [
    ['"År: " + 15', "Tekst og tall kan ikke legges sammen"],
    ["1/0", "Deling med null"],
    ["[1,2][2]", "Plassen finnes ikke i listen"],
  ]) {
    const reason = explain(run(source).error);
    assert.equal(nb[reason.title], title);
  }
  assert.equal(explain(run('raise LookupError("ukjent")').error), null);
});

test("skilpaddens posisjon, retning og avstand", async () => {
  py.FS.writeFile(
    "/skolepy/turtle.py",
    await readFile(new URL("../src/python/skolepy_turtle.py", import.meta.url)),
  );
  py.runPython("import js; js.skolepyTurtle = lambda batch: None");
  const result = run(`import turtle
t = turtle.Turtle()
t.speed(0)
t.forward(100)
print(t.pos(), t.heading())
t.left(90)
print(round(t.heading()), t.distance(0, 0))`);
  assert.equal(result.error, null);
  assert.deepEqual(output, ["(100.00,0.00) 0.0", "90 100.0"]);
});

for (const entry of help.entries) {
  for (const [i, example] of entry.examples.entries()) {
    for (const { languages, code } of programs(example)) {
      if (needsBrowser(example, code)) continue;
      test(`Python-hjelp: ${entry.id} #${i + 1} (${languages})`, () => {
        assert.deepEqual(run(code), { error: null, interrupted: false, stoppedAt: null });
        assert.doesNotMatch([...output, ...errors].join("\n"), /Warning/);
      });
    }
  }
}
