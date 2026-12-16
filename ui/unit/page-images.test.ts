// Sidebildene til PDF-en (web/pageImages.ts). `modern-screenshot` sier ikke fra når siden ikke lot
// seg tegne, så en blank side må stoppes her: "" får motoren til å avvise eksporten.
import { beforeEach, expect, it, vi } from "vitest";
import { pageImages } from "../src/web/pageImages";

const { domToCanvas } = vi.hoisted(() => ({ domToCanvas: vi.fn() }));
vi.mock("modern-screenshot", () => ({ domToCanvas }));

const WHITE = 255;
const INK = 17;
const TRANSPARENT = 0;

/** Et lerret på fire piksler der alle har verdien `fill`, unntatt eventuelt én med blekk. */
function canvas(fill: number, ink = false) {
  const data = new Uint8ClampedArray(16).fill(fill);
  if (ink) data.set([INK, INK, INK, 255], 12);
  return {
    width: 2,
    height: 2,
    getContext: () => ({ fillRect() {}, getImageData: () => ({ data }) }),
    toDataURL: () => "data:image/jpeg;base64,SIDE",
  };
}

const page = {} as HTMLElement;

beforeEach(() => domToCanvas.mockReset());

it("koder en side med blekk, også på ett eneste punkt", async () => {
  domToCanvas.mockResolvedValue(canvas(WHITE, true));
  expect(await pageImages([page])).toEqual(["SIDE"]);
});

it.each([
  ["hvitt", WHITE],
  ["gjennomsiktig", TRANSPARENT],
])("stopper ved en side som bare er %s", async (_, fill) => {
  domToCanvas
    .mockResolvedValueOnce(canvas(WHITE, true))
    .mockResolvedValueOnce(canvas(fill))
    .mockResolvedValue(canvas(WHITE, true));
  expect(await pageImages([page, page, page])).toEqual(["SIDE", ""]);
  expect(domToCanvas).toHaveBeenCalledTimes(2);
});
