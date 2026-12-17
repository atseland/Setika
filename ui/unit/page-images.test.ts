// Sidebildene til PDF-en (web/pageImages.ts). `modern-screenshot` sier ikke fra når siden ikke lot
// seg tegne, så en blank side, eller en side der et bilde mangler, må stoppes her: "" får motoren til
// å avvise eksporten. Grensene for PDF-en stopper eksporten før sidene tegnes (E87).
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { pageImages } from "../src/web/pageImages";

const { domToCanvas } = vi.hoisted(() => ({ domToCanvas: vi.fn() }));
vi.mock("modern-screenshot", () => ({ domToCanvas }));

const WHITE = 255;
const INK = 17;
const TRANSPARENT = 0;

type Region = [number, number, number, number];

/** Et lerret på 2 × 2 piksler der alle har verdien `fill`, unntatt eventuelt én med blekk. Er
 * `blank` gitt, er området det beskriver helt hvitt (et bilde som ikke kom med). */
function canvas(fill: number, ink = false, blank?: Region, data = "SIDE") {
  const pixels = new Uint8ClampedArray(16).fill(fill);
  if (ink) pixels.set([INK, INK, INK, 255], 12);
  return {
    width: 2,
    height: 2,
    getContext: () => ({
      fillRect() {},
      getImageData: (...region: Region) => ({
        data:
          blank && region.join() === blank.join() ? new Uint8ClampedArray(16).fill(WHITE) : pixels,
      }),
    }),
    toDataURL: () => `data:image/jpeg;base64,${data}`,
  };
}

const rect = (left: number, top: number, width: number, height: number) => ({
  left,
  top,
  right: left + width,
  bottom: top + height,
});

/** En side på 100 × 100 CSS-piksler ved (10, 10) med bildene `images`. */
function page(images: object[] = []) {
  return {
    getBoundingClientRect: () => rect(10, 10, 100, 100),
    querySelectorAll: () => images,
  } as unknown as HTMLElement;
}

/** Et bilde ved (30, 40) på 20 × 10 CSS-piksler; `ink` sier om kildebildet har innhold. */
const picture = (ink: boolean) => ({ getBoundingClientRect: () => rect(30, 40, 20, 10), ink });
/** Området bildet over har på lerretet (to piksler per CSS-piksel, fra sidens hjørne). */
const PICTURE: Region = [40, 60, 40, 20];

beforeEach(() => {
  domToCanvas.mockReset();
  // Kildebildet tegnes ned på et lite lerret for å se om det har innhold.
  let source: { ink: boolean } | undefined;
  vi.stubGlobal("document", {
    createElement: () =>
      Object.assign(canvas(WHITE), {
        getContext: () => ({
          drawImage: (image: { ink: boolean }) => {
            source = image;
          },
          getImageData: () => ({
            data: new Uint8ClampedArray(16).fill(source?.ink ? INK : WHITE),
          }),
        }),
      }),
  });
});
afterEach(() => vi.unstubAllGlobals());

it("koder en side med blekk, også på ett eneste punkt", async () => {
  domToCanvas.mockResolvedValue(canvas(WHITE, true));
  expect(await pageImages([page()])).toEqual(["SIDE"]);
});

it.each([
  ["hvitt", WHITE],
  ["gjennomsiktig", TRANSPARENT],
])("stopper ved en side som bare er %s", async (_, fill) => {
  domToCanvas
    .mockResolvedValueOnce(canvas(WHITE, true))
    .mockResolvedValueOnce(canvas(fill))
    .mockResolvedValue(canvas(WHITE, true));
  expect(await pageImages([page(), page(), page()])).toEqual(["SIDE", ""]);
  expect(domToCanvas).toHaveBeenCalledTimes(2);
});

it("stopper ved en side der et bilde med innhold mangler på lerretet", async () => {
  domToCanvas
    .mockResolvedValueOnce(canvas(WHITE, true))
    .mockResolvedValueOnce(canvas(WHITE, true, PICTURE))
    .mockResolvedValue(canvas(WHITE, true));
  const pages = [page([picture(true)]), page([picture(true)]), page()];
  expect(await pageImages(pages)).toEqual(["SIDE", ""]);
  expect(domToCanvas).toHaveBeenCalledTimes(2);
});

it("godtar et tomt bilde som er tomt på lerretet, og et bilde som kom med", async () => {
  domToCanvas
    .mockResolvedValueOnce(canvas(WHITE, true, PICTURE))
    .mockResolvedValue(canvas(WHITE, true));
  expect(await pageImages([page([picture(false)]), page([picture(true)])])).toEqual([
    "SIDE",
    "SIDE",
  ]);
});

it("avviser over 100 sider før noen side tegnes", async () => {
  domToCanvas.mockResolvedValue(canvas(WHITE, true));
  await expect(pageImages(Array.from({ length: 101 }, () => page()))).rejects.toMatchObject({
    code: "export.pdfTooLarge",
    params: { pages: "100", mib: "40" },
  });
  expect(domToCanvas).not.toHaveBeenCalled();
});

it("stopper når bildene til sammen blir over 40 MB, uten å tegne resten", async () => {
  // Hver side er 16 MiB som JPEG; den tredje går over grensen.
  const big = "A".repeat(((16 * 2 ** 20) / 3) * 4);
  domToCanvas.mockImplementation(async () => canvas(WHITE, true, undefined, big));
  await expect(pageImages(Array.from({ length: 10 }, () => page()))).rejects.toMatchObject({
    code: "export.pdfTooLarge",
  });
  expect(domToCanvas).toHaveBeenCalledTimes(3);
});
