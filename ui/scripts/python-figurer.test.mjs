// Det appen leser ut av en matplotlib-figur (skolepy_mpl.py): alt-teksten, seriene til «Send til CAS og
// grafikk», og om «Lettlest» kan tegne figuren på nytt eller må vise originalen.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";
import { loadPyodide } from "pyodide";
import { readableFigure } from "../src/python/readableFigure.ts";
import { pyodideDir } from "./pyodide-dir.mjs";

let py;
const figures = [];
before(async () => {
  py = await loadPyodide({ indexURL: pyodideDir() });
  await py.loadPackage(["numpy", "matplotlib"], { messageCallback: () => {} });
  py.FS.mkdirTree("/skolepy");
  for (const name of ["skolepy.py", "skolepy_mpl.py"])
    py.FS.writeFile(
      `/skolepy/_${name}`,
      await readFile(new URL(`../src/python/${name}`, import.meta.url)),
    );
  globalThis.skolepyFigure = (_png, _width, _height, description, data, layout) =>
    figures.push([description, data, layout].map((text) => JSON.parse(text)));
  py.runPython("import sys; sys.path.insert(0, '/skolepy'); import _skolepy");
  const dir = py.runPython("_skolepy.WORKDIR");
  py.FS.mkdirTree(dir);
  py.FS.chdir(dir);
});

/** Figuren koden tegner: beskrivelsen av aksen, seriene som «slag antall», og Lettlest-figuren. */
function draw(code) {
  figures.length = 0;
  py.globals.set("source", `import numpy as np\nimport matplotlib.pyplot as plt\n${code}`);
  const { error } = JSON.parse(py.runPython("_skolepy.run(source, [])"));
  assert.equal(error, null, code);
  assert.equal(figures.length, 1, code);
  const [description, data, layout] = figures[0];
  return {
    axis: description.axes[0],
    sent: data?.series.map((s) => `${s.kind} ${s.points.length}`) ?? [],
    readable: readableFigure(layout),
  };
}

test("en linje uten strek er punkter i alt-teksten, i sendingen og i Lettlest", () => {
  for (const style of ['"o"', '"ro"', 'linestyle="", marker="x"', 'marker="o", linewidth=0']) {
    const { axis, sent, readable } = draw(`plt.plot([1, 2, 3, 4], [2, 5, 3, 7], ${style})`);
    assert.deepEqual([axis.curves, axis.points], [0, 4], style);
    assert.deepEqual(sent, ["points 4"], style);
    assert.deepEqual(
      readable.series.map((s) => [s.paths.length, s.marks.length, s.scatter !== null]),
      [[0, 0, true]],
      style,
    );
  }
  // Strek med merker er fortsatt en kurve, og navnet følger punktene.
  const line = draw('plt.plot([1, 2, 3], [2, 5, 3], "o-")');
  assert.deepEqual([line.axis.curves, line.axis.points, line.sent], [1, 0, ["line 3"]]);
  assert.equal(line.readable.series[0].paths.length, 1);
  const named = draw('plt.plot([1, 2], [2, 5], "o", label="Måling")\nplt.legend()');
  assert.deepEqual(named.axis.labels, ["Måling"]);
  assert.deepEqual(
    named.readable.legend.rows.map((row) => row.name),
    ["Måling"],
  );
});

test("Lettlest gir merkene samme form og størrelse som scatter", () => {
  const glyph = (code) => draw(code).readable.series[0].scatter;
  assert.deepEqual(
    glyph('plt.plot([1, 2], [3, 4], "s", markersize=8)'),
    glyph('plt.scatter([1, 2], [3, 4], s=64, marker="s")'),
  );
});

test("feilstreker og stolper: bare målepunktene er en serie", () => {
  const bars = draw('plt.errorbar([1, 2, 3], [2, 5, 3], yerr=0.5, fmt="o", capsize=3)');
  assert.deepEqual([bars.axis.curves, bars.axis.points, bars.sent], [0, 3, ["points 3"]]);
  const stem = draw("plt.stem([1, 2, 3], [2, 5, 3])");
  assert.deepEqual([stem.axis.curves, stem.axis.points, stem.axis.guides], [0, 3, 1]);
  assert.deepEqual(stem.sent, ["points 3"]);
});

test("navnet på feilstreker og stolper følger med til forklaringen og sendingen", () => {
  for (const code of [
    'plt.errorbar([1, 2], [2, 5], yerr=0.5, label="Måling")',
    'plt.errorbar([1, 2], [2, 5], yerr=0.5, fmt="o", capsize=3, label="Måling")',
    'plt.stem([1, 2], [2, 5], label="Måling")',
  ]) {
    const { axis } = draw(code);
    assert.deepEqual(axis.labels, ["Måling"], code);
    assert.deepEqual(
      figures[0][1].series.map((s) => s.name),
      ["Måling"],
      code,
    );
  }
  draw("plt.errorbar([1, 2], [2, 5], yerr=0.5)");
  assert.equal(figures[0][1].series[0].name, "");
});

test("et boksplott er ikke kurver, og et markert område er ikke en søyle", () => {
  const box = draw("plt.boxplot([[1, 2, 3, 4, 20], [2, 3, 4]])");
  assert.deepEqual([box.axis.boxes, box.axis.curves, box.axis.points], [2, 0, 0]);
  assert.deepEqual([box.sent, box.readable], [[], null]);
  const filled = draw("plt.boxplot([1, 2, 3, 4], patch_artist=True)\nplt.plot([1, 2], [1, 2])");
  assert.deepEqual([filled.axis.boxes, filled.axis.curves, filled.sent], [1, 1, ["line 2"]]);
  const span = draw("plt.bar([1, 2], [3, 4])\nplt.axvspan(1, 2)\nplt.axhspan(1, 2)");
  assert.deepEqual([span.axis.bars, span.axis.spans, span.axis.boxes], [2, 2, 0]);
});

test("markevery uten strek: bare punktene som vises, telles og sendes", () => {
  const dots = (every, more = "") =>
    draw(`plt.plot(range(5), [2, 5, 3, 7, 1], "o", markevery=${every})${more}`);
  for (const [every, n] of [
    ["2", 3],
    ["(1, 2)", 2],
    ["[0, 3]", 2],
    ["slice(1, 4)", 3],
    ["[True, False, False, False, True]", 2],
  ]) {
    const { axis, sent } = dots(every);
    assert.deepEqual([axis.points, sent], [n, [`points ${n}`]], every);
  }
  // Et desimaltall er avstanden mellom merkene, regnet i figuren.
  const spaced = draw('plt.plot(range(1, 101), range(1, 101), "o", markevery=0.2)');
  assert.ok(spaced.axis.points > 1 && spaced.axis.points < 20, String(spaced.axis.points));
  assert.deepEqual(spaced.sent, [`points ${spaced.axis.points}`]);
  // Tomme verdier vises ikke.
  const gap = draw('plt.plot([1, 2, 3], [2, np.nan, 3], "o")');
  assert.deepEqual([gap.axis.points, gap.sent], [2, ["points 2"]]);
  dots("(1, 2)");
  assert.deepEqual(figures[0][1].series[0].points, [
    [1, 5],
    [3, 7],
  ]);
  // Med strek er alle punktene med i kurven.
  assert.deepEqual(draw('plt.plot([1, 2, 3], [2, 5, 3], "o-", markevery=2)').sent, ["line 3"]);
  // Tekst på aksen kan ikke til grafikken, heller ikke med markevery.
  assert.deepEqual(draw('plt.plot(["a", "b"], [2, 5], "o", markevery=2)').sent, []);
});

test("Lettlest viser originalen når noe i figuren ikke kan tegnes på nytt", () => {
  const plot = "plt.plot([1, 2, 3], [2, 5, 3])\n";
  for (const code of [
    "plt.axhline(2)",
    "plt.axvline(2)",
    "plt.axvspan(1, 2)",
    "plt.quiver([0, 1], [0, 1], [1, 1], [2, 0])",
    "plt.fill_between([1, 2, 3], [2, 5, 3])",
    "plt.hlines([1, 2], 0, 3)",
    "plt.vlines([1, 2], 0, 3)",
    'plt.annotate("her", (2, 5), (1, 4), arrowprops={})',
    "plt.contour(np.arange(9).reshape(3, 3))",
    "plt.gca().add_patch(plt.Circle((2, 3), 1))",
    "plt.errorbar([1, 2], [2, 5], yerr=0.5)",
    "plt.step([1, 2, 3], [2, 5, 3])",
    "plt.stem([1, 2, 3], [2, 5, 3])",
    "plt.imshow([[1, 2], [3, 4]])",
    'plt.text(0.1, 0.9, "t", transform=plt.gca().transAxes)',
    'plt.title("venstre", loc="left")',
    'plt.suptitle("over")',
    'plt.axis("off")',
    // Åpne ringer betyr noe annet enn fylte.
    'plt.plot([1], [2], "o", markerfacecolor="white")',
    'plt.scatter([1], [2], facecolors="none", edgecolors="red")',
    // En pil uten tekst, slik vektorer tegnes.
    'plt.annotate("", xy=(2, 5), xytext=(1, 2), arrowprops={"arrowstyle": "->"})',
    'plt.legend(["Oslo"], title="Temperatur (°C)")',
    'plt.figlegend(["Oslo"], title="Temperatur (°C)")',
    // Matteskrift og dreid tekst.
    'plt.title("$x^2$")',
    'plt.title(r"Pris (\\$)")',
    'plt.xlabel("$x$")',
    'plt.ylabel("$y$")',
    'plt.legend(["$x^2$"])',
    'plt.text(1.5, 3, "$a$")',
    'plt.text(1.5, 3, "her", rotation=30)',
    'plt.xticks([1, 2], ["$\\\\pi$", "b"])',
    'plt.xticks([1, 2], ["$x^2$", "b"])',
    "plt.xticks(rotation=45)",
    'plt.ylabel("y", rotation=0)',
    "plt.plot([1, 2], [3e6, 5e6])\nplt.ticklabel_format(useMathText=True)",
  ])
    assert.equal(draw(plot + code).readable, null, code);
});

test("to delplott med felles x-akse er ikke én figur med to y-akser", () => {
  for (const shape of ["2, 1", "1, 2"]) {
    const code = `_, (a, b) = plt.subplots(${shape}, sharex=True)`;
    const plots = "a.plot([1, 2], [1, 2])\nb.plot([1, 2], [5, 3])";
    assert.equal(draw(`${code}\n${plots}`).readable, null, shape);
  }
});

test("det eleven har skjult, er ikke med i alt-teksten eller sendingen", () => {
  for (const hidden of [
    'plt.plot([1, 2], [3, 4], "o", visible=False)',
    "plt.plot([1, 2], [3, 4], visible=False)",
    "plt.scatter([1, 2], [3, 4], visible=False)",
  ]) {
    const { axis, sent } = draw(`plt.plot([1, 2, 3], [2, 5, 3])\n${hidden}`);
    assert.deepEqual([axis.curves, axis.points, sent], [1, 0, ["line 3"]], hidden);
  }
});

test("Lettlest holder svært små tall fra hverandre", () => {
  const plot = ([x1, x2], style) =>
    draw(`plt.plot([${x1}, ${x2}], [1, 2], ${style})`).readable.series[0];
  const scatter = (code) => draw(code).readable.series[0].scatter.ds.join("");
  const normal = plot(["1", "2"], '"o"').scatter.ds.join("");
  assert.equal(plot(["1e-8", "2e-8"], '"o"').scatter.ds.join(""), normal);
  assert.equal(
    scatter("plt.scatter([1e-8, 2e-8], [1, 2])"),
    scatter("plt.scatter([1, 2], [1, 2])"),
  );
});

test("Lettlest tegner fortsatt kurver, punkter, søyler, kaker, tekst, rutenett og to y-akser", () => {
  for (const code of [
    'plt.plot([1, 2], [1, 2])\nplt.title("Pris ($)")\nplt.ylabel("kr")',
    'plt.plot([1, 200], [1, 2])\nplt.xscale("log")',
    'plt.plot([1, 3], [1, 2])\nplt.xscale("log")',
    'plt.plot([1, 2], [1, 2], label="f")\nplt.legend()\nplt.grid()\nplt.title("t")',
    'plt.plot([1, 2], [1, 2])\nplt.text(1.5, 1.5, "her")\nplt.xlabel("x")',
    "plt.scatter([1, 2], [3, 4])",
    "plt.bar([1, 2], [3, 4])",
    "plt.hist([1, 2, 2, 3])",
    'plt.pie([1, 2], labels=["a", "b"], autopct="%1.0f%%")',
    'plt.plot([1, 2], [1, 2])\nplt.twinx().plot([1, 2], [5, 3], "o")',
  ])
    assert.notEqual(draw(code).readable, null, code);
});
