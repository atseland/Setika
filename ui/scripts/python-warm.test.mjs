// Oppvarmingen av matplotlib (warm_matplotlib i skolepy.py) i en egen Python-tolk, fordi den bare
// gjør noe før pyplot er importert første gang.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { loadPyodide } from "pyodide";
import { pyodideDir } from "./pyodide-dir.mjs";

test("oppvarmingen bruker ikke elevens filer, og elevens moduler virker etterpå", async () => {
  const output = [];
  const py = await loadPyodide({ indexURL: pyodideDir(), stdout: (line) => output.push(line) });
  await py.loadPackage(["numpy", "matplotlib"], { messageCallback: () => {} });
  py.FS.mkdirTree("/skolepy");
  for (const [name, source] of [
    ["_skolepy.py", "skolepy.py"],
    ["_skolepy_mpl.py", "skolepy_mpl.py"],
  ])
    py.FS.writeFile(
      `/skolepy/${name}`,
      await readFile(new URL(`../src/python/${source}`, import.meta.url)),
    );
  py.runPython("import sys; sys.path.insert(0, '/skolepy'); import _skolepy");
  const dir = py.runPython("_skolepy.WORKDIR");
  py.FS.mkdirTree(dir);
  py.FS.chdir(dir);
  // Eleven har en egen cycler.py (samme navn som en avhengighet av matplotlib) og har kjørt den.
  py.FS.writeFile(`${dir}/cycler.py`, 'NAVN = "elev"\n');
  py.globals.set("source", "import cycler\nprint(cycler.NAVN)");
  const run = () => JSON.parse(py.runPython('_skolepy.run(source, ["cycler"])'));
  assert.equal(run().error, null);
  assert.deepEqual(output.splice(0), ["elev"]);

  py.runPython("_skolepy.warm_matplotlib()");
  assert.equal(py.runPython("'matplotlib.pyplot' in sys.modules"), true);
  assert.doesNotMatch(py.runPython("sys.modules['cycler'].__file__"), /skolepy\/cycler/);

  // Elevens egen cycler gjelder fortsatt i elevens kjøring.
  assert.equal(run().error, null);
  assert.deepEqual(output.splice(0), ["elev"]);
});
