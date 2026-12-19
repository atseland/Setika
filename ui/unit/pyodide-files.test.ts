// Adressene webappen henter Pyodide på forhånd fra (python/pyodideFiles.ts): de samme som workeren
// ber om, med avhengighetene fra låsefila og bare pakkene i PRELOAD.
import { expect, it } from "vitest";
import { CORE_FILES as SCRIPT_CORE_FILES } from "../scripts/pyodide-dir.mjs";
import { CORE_FILES, PRELOAD, preloadUrls, wheelFiles } from "../src/python/pyodideFiles";

const pkg = (name: string, depends: string[] = []) => ({ file_name: `${name}.whl`, depends });
const lock = {
  packages: {
    numpy: pkg("numpy"),
    matplotlib: pkg("matplotlib", ["numpy", "pillow", "python-dateutil"]),
    pillow: pkg("pillow"),
    "python-dateutil": pkg("python-dateutil", ["six"]),
    six: pkg("six"),
    scipy: pkg("scipy", ["numpy"]),
    pandas: pkg("pandas", ["numpy"]),
  },
};

it("kjernefilene er de samme som settet bygges og nøkles med", () => {
  expect(CORE_FILES).toEqual(SCRIPT_CORE_FILES);
});

it("tar med avhengighetene én gang, før pakken, og ingenting utenfor PRELOAD", () => {
  expect(PRELOAD).toEqual(["numpy", "matplotlib"]);
  expect(wheelFiles(lock, PRELOAD)).toEqual([
    "numpy.whl",
    "pillow.whl",
    "six.whl",
    "python-dateutil.whl",
    "matplotlib.whl",
  ]);
});

it("gir kjernen, låsefila og hjulene under settets adresse", () => {
  const urls = preloadUrls("https://x/app/pyodide/abc/", lock);
  expect(urls.slice(0, 5)).toEqual([
    ...CORE_FILES.map((file) => `https://x/app/pyodide/abc/${file}`),
    "https://x/app/pyodide/abc/pyodide-lock.json",
  ]);
  expect(urls).toContain("https://x/app/pyodide/abc/matplotlib.whl");
  // scipy lastes når koden importerer den (KR13), og hentes ikke på forhånd.
  expect(urls).not.toContain("https://x/app/pyodide/abc/scipy.whl");
  expect(urls.some((url) => url.includes("pandas"))).toBe(false);
});

it("kaster når låsefila mangler en pakke", () => {
  expect(() => wheelFiles({ packages: { scipy: pkg("scipy", ["numpy"]) } }, ["scipy"])).toThrow(
    /numpy/,
  );
});
