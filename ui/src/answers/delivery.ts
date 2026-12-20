// Besvarelsen og PDF-en (docs/besvarelse.md, D341): «Arbeid / Besvarelse», CAS-loggen som vedlegg
// (Q8) og eksporten. Motoren eier innholdet (`delivery_view`,
// crates/setika-api/src/assignments/delivery.rs); her ligger bare visningsvalget. Toppteksten som
// ikke er sendt ennå, ligger i `header.ts`. Besvarelsen vises av components/answers/AnswerSheet.tsx,
// og sidene som skrives ut, av components/answers/DeliveryPages.tsx, med de samme bladene.
import { createSignal } from "solid-js";
import { flushEdits } from "../state/documentScope";
import type { DeliveryView } from "../generated/dto";
import { t } from "../i18n";
import { flushView } from "../state/prefs";
import { change, stopAnimations } from "../state";
import { inform, warnUser } from "../state/toast";
import { call, inWeb, logError, reasonText } from "../backend/transport";
import { inSeb } from "../shared/seb";
import { inTao } from "../web/tao";

export type DeliveryMode = "work" | "answers";
/** «Arbeid» eller «Besvarelse». */
export const [deliveryMode, setDeliveryMode] = createSignal<DeliveryMode>("work");

export const deliveryApi = {
  view: async () => {
    await flushView();
    return call("delivery_view");
  },
  setLog: (attached: boolean) => call("delivery_set_log", { attached }),
  setUnansweredHidden: (hidden: boolean) => call("delivery_set_unanswered_hidden", { hidden }),
};

/** Legg CAS-loggen ved PDF-en, eller ta den bort (Q8). */
export const attachLog = (attached: boolean) => change(deliveryApi.setLog(attached));

/** Ta «(ikke besvart)» bort fra leveringen, eller sett den tilbake (E38 (10)). */
export const hideUnanswered = (hidden: boolean) => change(deliveryApi.setUnansweredHidden(hidden));

/**
 * Besvarelsen som skrives ut nå. Sidene monteres utenfor appen (`DeliveryPrint`), og `ready` kalles
 * når de er delt i sider.
 */
export const [printing, setPrinting] = createSignal<{
  view: DeliveryView;
  ready: (pages: number) => void;
  failed: (reason: unknown) => void;
}>();

/** Eksporten pågår (L1-G-3): knappen viser «Lager PDF …» og tar ikke nye trykk. */
export const [exporting, setExporting] = createSignal(false);

/**
 * Lages PDF-en av bilder av sidene? Bare i webappen i Safe Exam Browser, som ikke har utskrift
 * (`window.print()` gjør ingenting der, uten å si fra), og i en prøve i TAO, der PDF-en går til
 * prøven og ikke til en fil (`web/tao.ts`). Ellers gir utskriften en PDF med ekte tekst.
 */
export const imagePdf = () => inWeb && (inSeb() || inTao);

/**
 * Webappen: spørsmålet før eksporten står åpent; `answer(true)` fortsetter, `answer(false)` avbryter.
 * Det forklarer utskriftsdialogen (nettleserens utskrift lager PDF-en, og eleven må selv velge
 * «Lagre som PDF»; T3-C-5, forslag fra implementereren), eller i SEB at PDF-en er bilder.
 */
export const [pdfHint, setPdfHint] = createSignal<{ answer: (go: boolean) => void }>();

const askPdfHint = () =>
  new Promise<boolean>((resolve) =>
    setPdfHint({
      answer: (go) => {
        setPdfHint(undefined);
        resolve(go);
      },
    }),
  );

/**
 * Tillegg til utskriftsarket i appen på Linux: WebKitGTK runder sidehøyden i utskriften ned til
 * hele piksler av en litt ulik bredde (ca. 1121), så en side på 297 mm (1122,5) får en tom side
 * etter seg. 2 px tas av den tomme bunnpolstringen, så innholdsflaten er den samme.
 */
const WEBKITGTK_PRINT = `
.delivery-print .d-page { height: calc(297mm - 2px); padding-bottom: calc(14mm - 2px) }
`;

/** «Eksporter PDF …»: det siste eleven skrev, delt i sider, til en fil. */
export async function exportPdf(): Promise<void> {
  if (exporting() || pdfHint()) return;
  // Utskriftsdialogen sier ikke at PDF er valget, og bildene i SEB har ikke tekst; forklar først. Før
  // `exporting`: en avbrutt forklaring skal ikke etterlate knappen i «Lager PDF …».
  // I en prøve i TAO er PDF-en besvarelsen og går rett til prøven (`web/tao.ts`), så ingen forklaring.
  if (inWeb && !inTao && !(await askPdfHint())) return;
  setExporting(true);
  try {
    // Glidere som går, stoppes, og det siste de sendte er med; det samme med svar og topptekst
    // som ikke er sendt. Ellers kunne dokumentet endre seg under utskriften (`export.pdfOutdated`).
    await stopAnimations();
    await flushEdits();
    const view = await deliveryApi.view();
    const pages = await new Promise<number>((ready, failed) =>
      setPrinting({ view, ready, failed }),
    );
    if (imagePdf()) {
      if ((await downloadPageImages(view.revision)) && !inTao)
        inform(() => t("delivery.downloaded"));
    } else if (await printPages(view.revision, pages)) inform(() => t("delivery.exported"));
  } catch (reason) {
    logError(reason);
    warnUser(() => t("delivery.exportFailed", { reason: reasonText(reason) }));
  } finally {
    setPrinting(undefined);
    setExporting(false);
  }
}

/** PDF uten utskrift: hver side i kopien blir et bilde, og motoren lager filen. */
async function downloadPageImages(revision: string): Promise<boolean> {
  const { pageImages } = await import("../web/pageImages");
  const images = await pageImages([
    ...document.querySelectorAll<HTMLElement>(".delivery-print .d-page"),
  ]);
  return (await call("export_pages_pdf", { revision, images })).done;
}

/** Skriv ut kopien (`DeliveryPrint`) til en PDF: skallet i appen, nettleseren i webappen. */
async function printPages(revision: string, pages: number): Promise<boolean> {
  // Bare under utskriften: A4 uten marger (sidene har egne marger), og bare sidene vises.
  const page = document.createElement("style");
  page.textContent = "@page { size: A4; margin: 0 }";
  if (!inWeb && navigator.userAgent.includes("Linux")) page.textContent += WEBKITGTK_PRINT;
  document.head.append(page);
  document.documentElement.classList.add("delivery-printing");
  try {
    // La WebKit legge ut kopien med @page før filvelgeren åpnes.
    // Skjulte vinduer kan ha stanset animasjonsrammer.
    await document.fonts.ready;
    if (!document.hidden) {
      await new Promise<void>((resolve) => {
        const timer = window.setTimeout(resolve, 250);
        requestAnimationFrame(() =>
          requestAnimationFrame(() => {
            clearTimeout(timer);
            resolve();
          }),
        );
      });
    }
    return (await call("export_pdf", { revision, pages })).done;
  } finally {
    page.remove();
    document.documentElement.classList.remove("delivery-printing");
  }
}
