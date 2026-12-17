// Sidene i PDF-en (docs/besvarelse.md, fase 4): én komponent og ett utskriftsark gir både
// forhåndsvisningen og PDF-en. Sidene er faste A4-bokser med topptekst på hver (K11), og innholdet
// deles i sider her, ikke av webviewen: WebKit har ikke sidemarg-bokser (@page-topptekst), og en
// fast topptekst eller en gjentatt tabellhode er ikke til å stole på i både WebKit og WebView2.
// Da blir forhåndsvisningen også nøyaktig de sidene som leveres.
//
// Innholdet bygges som blokker (oppgavetittel, deloppgave, rader med figur, svaravsnitt, vedlegg)
// og legges på sidene etter at skriftene er lastet. En blokk som ikke får plass, deles (rader og
// avsnitt) eller flyttes til neste side, og en overskrift følger blokken etter. En rad som er
// bredere enn plassen, krympes (aldri klippes), og det samme gjør en blokk som alene er høyere
// enn en side.
import {
  createEffect,
  createRoot,
  For,
  flush,
  getOwner,
  onCleanup,
  runWithOwner,
  Show,
} from "solid-js";
import type { JSX } from "@solidjs/web";
import type {
  DeliveryHeader,
  DeliveryImage,
  DeliveryRow,
  DeliveryTask,
  DeliveryView,
} from "../../generated/dto";
import { EngineFailure, inWeb } from "../../backend/transport";
import { errorText, t } from "../../i18n";
import { answerPicture } from "../../space/snapshot";
import { pythonImageUrl } from "../../answers/pythonImages";
import { columnName } from "../../sheet/sheet";
import { rowLines } from "../../cas/lists";
import { rowSliderValues } from "../../cas/sliderText";
import { cellInk } from "../sheet/cellInk";
import SheetChart from "../sheet/SheetChart";
import Formula from "../common/Formula";
import Note from "../cas/Note";
import ResultLines from "../cas/ResultLines";
import "../../styles/delivery.css";

interface Block {
  node: HTMLElement;
  columnHeader?: HTMLElement;
  /** Starter på en ny side (en ny oppgave, vedlegget). */
  newPage?: boolean;
  /** En overskrift: står ikke alene nederst på en side. */
  keep?: boolean;
  /** Hvordan blokken deles når den ikke får plass. */
  split?: "rows" | "words" | "code";
}

const el = (node: JSX.Element) => node as HTMLElement;

/** «Kandidat 123 · Matematikk 1T» til venstre i toppteksten; tomme felt utelates. */
export function headerLeft(header: DeliveryHeader): string {
  const candidate = header.candidate.trim();
  return [candidate && t("delivery.candidateOnPage", { candidate }), header.subject.trim()]
    .filter(Boolean)
    .join(" · ");
}

function Row(props: { row: DeliveryRow }) {
  const row = () => props.row.row;
  const latex = () => row().inputDisplay ?? row().inputViewLatex;
  const failed = () => row().status === "error";
  return (
    <div class="d-row">
      <span class="d-nr">
        ({row().row})
        <Show when={props.row.surface === "space"}>
          <span class="tag3d">{t("answers.space")}</span>
        </Show>
      </span>
      <span class="d-math">
        <Show when={latex()} fallback={<span>{row().input}</span>}>
          <Formula latex={latex()} text={row().input} />
        </Show>
        <Show when={failed()}>
          <span class="d-out d-failed">
            <Show when={row().error} fallback={t("answers.rowError")}>
              {(error) => <>{errorText(error())}</>}
            </Show>
          </span>
        </Show>
        <Show when={!failed() && row().result.length > 0}>
          <span class="d-out">
            <ResultLines lines={rowLines(row())} />
          </span>
        </Show>
        {/* Verdiene glidene raden eier har nå; svaret over står symbolsk. */}
        <Show when={rowSliderValues(row())}>
          {(values) => <span class="d-out">{values()}</span>}
        </Show>
        {/* Beskjedene CAS viser under raden, uten knappene. */}
        <Show when={row().fromFigure}>{(note) => <Note class="d-note" note={note()} />}</Show>
        <Show when={row().newPoints}>{(note) => <Note class="d-note" note={note()} />}</Show>
        <Show when={row().note}>{(note) => <Note class="d-note" note={note()} />}</Show>
      </span>
    </div>
  );
}

/**
 * Radene til venstre og figuren til høyre (skissen). `figure` er SVG-en, eller `"space"` for en tom
 * plass i en fortsettelse; `name` er figurens navn for skjermlesere.
 */
function work(rows: HTMLElement[], figure: string | null, name = ""): HTMLElement {
  return el(
    <div class="d-work">
      <div class="d-rows">{rows}</div>
      <Show when={figure}>
        {(svg) => (
          <>
            {svg() === "space" ? (
              <div class="d-figure d-figure-space" aria-hidden="true" />
            ) : (
              <div
                class="d-figure"
                role="img"
                aria-label={name}
                // oxlint-disable-next-line solid/no-innerhtml -- SVG-en lages av motoren (setika-api/src/render/svg.rs), som escaper all tekst.
                innerHTML={svg()}
              />
            )}
          </>
        )}
      </Show>
    </div>,
  );
}

/** Avsnittene i et svar; en tom linje gir et tomt avsnitt. */
const paragraphs = (text: string): Block[] =>
  text
    .replace(/\s+$/, "")
    .split("\n")
    .map((line) => ({
      node: el(<p class="d-answer">{line || " "}</p>),
      split: "words" as const,
    }));

type Section = DeliveryTask["sections"][number];
/** `null`: PNG-en lot seg ikke dekode; det ene bildet får en plassholder, ikke hele visningen. */
type PythonImages = Map<DeliveryImage, HTMLImageElement | null>;
function taskBlocks(
  task: DeliveryTask,
  pictures: Map<Section, HTMLImageElement>,
  pythonImages: PythonImages,
  hideUnanswered: boolean,
): Block[] {
  const blocks: Block[] = [
    { node: el(<h2 class="d-task">{task.name}</h2>), newPage: true, keep: true },
  ];
  const markers = [...task.markers].reverse();
  const letterAt = (row: number) => markers.find(([r]) => r <= row)?.[1] ?? null;
  function sheetPart(letter: string | null) {
    if (!task.sheet) return;
    const cells = task.sheet.filter((cell) => letterAt(cell.row) === letter);
    if (cells.length) sheetRows(cells, blocks);
    else if (letter === null && !task.sheet.length)
      blocks.push({
        node: el(
          <p>
            {t("answers.sheet")} · {t("answers.emptyAttachment")}
          </p>,
        ),
      });
    for (const chart of task.charts)
      if (letterAt(chart.row) === letter)
        blocks.push({
          node: el(
            <div class="d-chart">
              <SheetChart data={chart} />
            </div>,
          ),
        });
  }
  /** Koden og utskriften fra siste kjøring av programmet til deloppgaven (`null`: uten deloppgave). */
  function pythonPart(letter: string | null) {
    const programs = task.python;
    if (!programs) return;
    if (letter === null && !programs.length) {
      blocks.push({
        node: el(
          <p>
            {t("answers.python")} · {t("answers.emptyAttachment")}
          </p>,
        ),
      });
      return;
    }
    const program = programs.find((p) => p.letter === letter);
    if (!program) return;
    blocks.push({ node: el(<h3 class="d-letter">{t("answers.python")}</h3>), keep: true });
    codeLines(program.code.split(/\r?\n/), blocks);
    if (!program.output) return;
    blocks.push({ node: el(<h3 class="d-letter">{t("delivery.output")}</h3>), keep: true });
    if (program.outdated)
      blocks.push({
        node: el(<p class="d-answer d-outdated">{t("delivery.outputOutdated")}</p>),
        keep: true,
      });
    const { head, omitted, tail } = program.output;
    codeLines(head, blocks);
    if (omitted > 0)
      blocks.push({
        node: el(<pre class="d-code d-omitted">{t("delivery.outputOmitted", { n: omitted })}</pre>),
      });
    codeLines(tail, blocks);
    // Figurene og turtle-tegningen fra samme kjøring, under utskriften, i den rekkefølgen de ble laget.
    for (const image of program.images) {
      const picture = pythonImages.get(image);
      if (picture === undefined) continue;
      if (picture === null) {
        blocks.push({
          node: el(
            <p class="d-answer d-outdated">
              {image.alt} ({t("delivery.imageBroken")})
            </p>,
          ),
        });
        continue;
      }
      const box = document.createElement("div");
      box.className = "d-pyimage";
      box.append(picture);
      blocks.push({ node: box });
    }
  }
  sheetPart(null);
  pythonPart(null);
  for (const section of task.sections) {
    if (section.letter)
      blocks.push({ node: el(<h3 class="d-letter">{section.letter})</h3>), keep: true });
    if (section.letter) sheetPart(section.letter);
    if (section.letter) pythonPart(section.letter);
    if (section.rows.length || section.figure) {
      const rows = section.rows.map((row) => el(<Row row={row} />));
      const name = section.letter
        ? t("answers.figure", { letter: section.letter })
        : t("answers.figureFirst");
      blocks.push({ node: work(rows, section.figure, name), split: "rows" });
    }
    const image = pictures.get(section);
    if (image) {
      const box = document.createElement("div");
      box.className = "d-space";
      box.append(image);
      blocks.push({ node: box });
    }
    if (!section.letter) continue;
    // I løsningsforslaget kan læreren slå «(ikke besvart)» av (E38 (10)).
    if (section.missing) {
      if (!hideUnanswered)
        blocks.push({ node: el(<p class="d-answer d-missing">{t("delivery.notAnswered")}</p>) });
    } else blocks.push(...paragraphs(section.answer ?? ""));
  }
  for (const orphan of task.orphans) {
    blocks.push({
      node: el(<h3 class="d-orphan">{t("answers.orphan", { letter: orphan.letter })}</h3>),
      keep: true,
    });
    blocks.push(...paragraphs(orphan.text));
  }
  return blocks;
}

type Cell = NonNullable<DeliveryTask["sheet"]>[number];
function cellStyle(cell: Cell | undefined): JSX.CSSProperties {
  return {
    color: cellInk(cell?.background),
    "font-weight": cell?.bold ? 700 : 400,
    "text-align": cell?.align === "right" ? "right" : cell?.align === "center" ? "center" : "left",
    background:
      cell?.background != null ? "#" + cell.background.toString(16).padStart(6, "0") : undefined,
    border: cell?.border ? "1px solid currentColor" : undefined,
  };
}
function sheetRows(cells: Cell[], blocks: Block[]) {
  for (const formulas of [false, true]) {
    blocks.push({
      node: el(
        <h3 class="d-letter">
          {t("answers.sheet")} · {formulas ? t("sheet.formulas") : t("sheet.values")}
        </h3>,
      ),
      keep: true,
    });
    const bands = new Map<number, Map<number, Map<number, Cell>>>();
    for (const cell of cells) {
      const band = Math.floor(cell.col / 6);
      let rows = bands.get(band);
      if (!rows) {
        rows = new Map();
        bands.set(band, rows);
      }
      let row = rows.get(cell.row);
      if (!row) {
        row = new Map();
        rows.set(cell.row, row);
      }
      row.set(cell.col, cell);
    }
    for (const [, rows] of [...bands].sort(([a], [b]) => a - b)) {
      const cols = [...new Set([...rows.values()].flatMap((r) => [...r.keys()]))].sort(
        (a, b) => a - b,
      );
      const head = () =>
        el(
          <div class="d-cells d-columns">
            <b>#</b>
            <For each={cols}>{(c) => <b>{columnName(c)}</b>}</For>
          </div>,
        );
      const columnHeader = head();
      blocks.push({ node: columnHeader, keep: true });
      for (const [r, data] of [...rows].sort(([a], [b]) => a - b)) {
        blocks.push({
          columnHeader,
          node: el(
            <div class="d-cells">
              <b>{r + 1}</b>
              <For each={cols}>
                {(c) => (
                  <span style={cellStyle(data.get(c))}>
                    {(formulas ? data.get(c)?.formula : null) ?? data.get(c)?.text ?? ""}
                  </span>
                )}
              </For>
            </div>,
          ),
        });
      }
    }
  }
}

/** Linjer med kode eller utskrift, hver for seg så sidene kan deles mellom dem. */
function codeLines(lines: string[], blocks: Block[]) {
  for (const line of lines) {
    // Begrens mengden tekst nettleseren må måle ved hvert sideskift.
    for (const chunk of line.match(/.{1,8192}/gsu) ?? [" "]) {
      blocks.push({ node: el(<pre class="d-code">{chunk}</pre>), split: "code" });
    }
  }
}

/** CAS-loggen som vedlegg (Q8): hele loggen per oppgave, også radene som er ute (○). */
function logBlocks(view: DeliveryView): Block[] {
  const blocks: Block[] = [
    { node: el(<h2 class="d-task">{t("delivery.appendix")}</h2>), newPage: true, keep: true },
  ];
  for (const task of view.tasks) {
    blocks.push({ node: el(<h3 class="d-log-task">{task.name}</h3>), keep: true });
    for (const row of task.log)
      blocks.push({
        node: el(
          <div class="d-log">
            <Row row={row} />
          </div>,
        ),
      });
  }
  return blocks;
}

/** Skriftene sidene bruker, lastet: før det er høydene feil. */
async function fontsLoaded() {
  const fonts = [
    '1em "STIX Two Math"',
    '1em "Atkinson Hyperlegible Next"',
    'bold 1em "Atkinson Hyperlegible Next"',
  ];
  await Promise.all(fonts.map((font) => document.fonts.load(font).catch(() => undefined)));
  await document.fonts.ready;
}

const tooWide = (row: HTMLElement) => row.scrollWidth > row.clientWidth + 1;

/**
 * Få radene i `node` innenfor plassen; de klippes aldri. Er en rad for bred ved siden av figuren,
 * flyttes figuren under radene, og det som ennå er for bredt, krympes til det får plass.
 */
function fitWidth(node: HTMLElement) {
  // WebKit bytter ellers x med matematisk kursiv-𝑥 før PDF-skriften velges.
  for (const mi of node.querySelectorAll(".d-math mi:not([mathvariant])")) {
    if (/^[a-zA-Z]$/.test(mi.textContent)) {
      mi.setAttribute("mathvariant", "normal");
      mi.classList.add("d-variable");
    }
  }
  const rows = () => [...node.querySelectorAll<HTMLElement>(".d-row")];
  if (
    node.classList.contains("d-work") &&
    node.querySelector(".d-figure") &&
    rows().some(tooWide)
  ) {
    node.classList.add("d-stacked");
  }
  for (const row of rows()) {
    if (!tooWide(row) || row.clientWidth === 0) continue;
    // WebKit har en minste skriftstørrelse for MathML ved CSS-zoom.
    // Mål ved full størrelse og skaler hele raden, også indeksene. Bredden måles med `max-content`, så
    // barna (flex og MathML) ikke krymper mot en smal rad. Endres `zoom` på sidene etter målingen,
    // legges raden ut litt annerledes (E69): `.delivery-scroll` reserverer plass til rullefeltet
    // for at skalaen ikke skal endre seg når sidene er delt opp.
    const available = row.clientWidth;
    row.style.width = "max-content";
    const width = row.scrollWidth + 2;
    const scale = Math.min(1, available / width);
    row.style.width = width + "px";
    row.style.transformOrigin = "top left";
    row.style.transform = `scale(${scale})`;
    // Høyden måles etter at bredden er satt: den er raden slik den står.
    row.style.marginBottom = -(1 - scale) * row.offsetHeight + "px";
  }
}

/** Del `blocks` på sider i `host`. `page` lager en tom side og gir kroppen innholdet går i. */
function paginate(
  host: HTMLElement,
  blocks: Block[],
  page: () => { page: HTMLElement; body: HTMLElement },
) {
  let body!: HTMLElement;
  const fresh = () => {
    const next = page();
    host.append(next.page);
    body = next.body;
  };
  const overflows = () => body.scrollHeight > body.clientHeight + 1;
  /** Står det bare overskrifter (eller ingenting) på siden? Da finnes ingen bedre side å flytte til. */
  const onlyHeadings = () =>
    [...body.children].every((child) => (child as HTMLElement).dataset.keep);
  /** Til en ny side, med overskriftene nederst på denne. */
  const nextPage = () => {
    const carried: Element[] = [];
    for (
      let heading = body.lastElementChild;
      heading instanceof HTMLElement && heading.dataset.keep;
      heading = body.lastElementChild
    ) {
      heading.remove();
      carried.unshift(heading);
    }
    fresh();
    body.append(...carried);
  };

  fresh();
  const queue = [...blocks].reverse();
  for (let block = queue.pop(); block; block = queue.pop()) {
    if (block.keep) block.node.dataset.keep = "1";
    if (block.newPage && body.childElementCount) fresh();
    body.append(block.node);
    fitWidth(block.node);
    if (!overflows()) continue;
    // Del blokken: det som får plass, står her, og resten kommer først i køen.
    const rest =
      block.split === "rows"
        ? splitRows(block, overflows)
        : block.split === "words" || block.split === "code"
          ? splitText(block, overflows)
          : undefined;
    if (rest) {
      queue.push(rest);
      continue;
    }
    block.node.remove();
    if (!onlyHeadings()) {
      nextPage();
      if (block.columnHeader && !body.childElementCount)
        body.append(block.columnHeader.cloneNode(true));
      queue.push(block);
      continue;
    }
    // Høyere enn en hel side: krymp den.
    body.append(block.node);
    shrinkToFit(block.node, overflows);
  }
}

/**
 * La så mange rader som får plass stå i blokken (minst én) og gi resten som en ny blokk. Gir
 * `undefined` når ikke en eneste rad får plass; da står blokken som den var.
 */
function splitRows(block: Block, overflows: () => boolean): Block | undefined {
  const rows = block.node.querySelector(".d-rows");
  if (!rows) return undefined;
  const moved: HTMLElement[] = [];
  while (overflows() && rows.childElementCount > 1) {
    const last = rows.lastElementChild as HTMLElement;
    last.remove();
    moved.unshift(last);
  }
  if (moved.length && !overflows()) {
    // Står figuren ved siden av, holdes plassen dens også i fortsettelsen; står den under, ikke.
    const beside =
      block.node.querySelector(".d-figure") && !block.node.classList.contains("d-stacked");
    return { node: work(moved, beside ? "space" : null), split: "rows" };
  }
  rows.append(...moved);
  return undefined;
}

/** Del avsnitt på ord og kode på Unicode-tegn. Behold innrykk og mellomrom i kode. */
function splitText(block: Block, overflows: () => boolean): Block | undefined {
  const text = block.node.textContent;
  const code = block.split === "code";
  const separator = code ? "" : " ";
  const words = code ? Array.from(text) : text.split(" ");
  // Det største antallet ord som får plass.
  let low = 0;
  let high = words.length - 1;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    block.node.textContent = words.slice(0, mid).join(separator);
    if (overflows()) high = mid - 1;
    else low = mid;
  }
  if (low === 0) {
    block.node.textContent = text;
    return undefined;
  }
  block.node.textContent = words.slice(0, low).join(separator);
  const node = block.node.cloneNode(false) as HTMLElement;
  node.textContent = words.slice(low).join(separator);
  return { node, split: block.split };
}

/** Krymp `node` til siden ikke lenger flyter over. */
function shrinkToFit(node: HTMLElement, overflows: () => boolean) {
  let zoom = Number(node.style.zoom || 1);
  while (overflows() && zoom > 0.2) {
    zoom *= 0.9;
    node.style.zoom = String(zoom);
  }
}

export default function DeliveryPages(props: {
  view: DeliveryView;
  /** Toppteksten som vises; i forhåndsvisningen også det som ennå ikke er sendt. */
  header: () => DeliveryHeader;
  /** Kalles med antall sider når sidene er delt opp. */
  onReady?: (pages: number) => void;
  onFailed: (reason: unknown) => void;
}) {
  let host!: HTMLDivElement;
  let dispose: (() => void) | undefined;
  let laid = "";
  let run = 0;
  onCleanup(() => {
    run++;
    dispose?.();
  });

  createEffect(
    () => props.view,
    (view) => {
      const pending = layout(view);
      const requested = run;
      void pending.catch((reason: unknown) => {
        if (requested === run) props.onFailed(reason);
      });
    },
  );

  async function layout(view: DeliveryView) {
    // Samme innhold (også samme topptekst og vedleggsvalg) gir de samme sidene.
    if (view.revision === laid) return props.onReady?.(host.childElementCount);
    const mine = ++run;
    await fontsLoaded();
    const pictures = new Map<Section, HTMLImageElement>();
    for (const task of view.tasks) {
      for (const section of task.sections) {
        if (!section.spaceFigure) continue;
        if (mine !== run) return;
        const picture = new Image();
        picture.alt = t("answers.spaceImage", {
          letter: section.letter ? section.letter + ")" : "",
        });
        picture.src = await answerPicture(task.source, section.letter, task.camera);
        await picture.decode();
        pictures.set(section, picture);
      }
    }
    // Figurene fra Python-kjøringene, også de som hører til oppgaver som ikke er valgt.
    const pythonImages: PythonImages = new Map();
    for (const task of view.tasks) {
      for (const program of task.python ?? []) {
        for (const image of program.images) {
          if (mine !== run) return;
          try {
            const picture = new Image();
            picture.alt = image.alt;
            picture.src = await pythonImageUrl(task.source, program.letter, image.id);
            // En PNG som har gyldig hode, men ikke lar seg dekode, stopper ikke de andre sidene.
            pythonImages.set(
              image,
              await picture.decode().then(
                () => picture,
                () => null,
              ),
            );
          } catch (reason) {
            // Er bildet byttet ut av en nyere kjøring, kommer en ny visning og en ny oppdeling.
            if (!(reason instanceof EngineFailure && reason.error.code === "python.imageGone"))
              throw reason;
          }
        }
      }
    }
    if (mine !== run) return;
    dispose?.();
    host.textContent = "";
    // Eget rotområde: sidene lever til neste oppdeling, ikke bare til effekten kjører igjen.
    const { owner, blocks } = runWithOwner(null, () =>
      createRoot((done) => {
        dispose = done;
        const blocks = [
          ...view.tasks.flatMap((task) =>
            taskBlocks(task, pictures, pythonImages, view.unansweredHidden),
          ),
          ...(view.casLogAttached ? logBlocks(view) : []),
        ];
        return { owner: getOwner(), blocks };
      }),
    );
    // I Solid 2 er dynamisk tekst og formler ikke satt inn før køen er kjørt; sidedelingen måler
    // høyden, så innholdet må stå der først (D6 i fase1-funn.md). `flush()` kalles utenfor roten:
    // inne i den regnes effektene som kjøres, som skriving i en eid kropp, og det er ikke lov.
    flush();
    let number = 0;
    paginate(host, blocks, () => {
      const n = ++number;
      const made = runWithOwner(owner, () => {
        let body!: HTMLDivElement;
        const page = el(
          <div class="d-page" data-page={n}>
            <div class="d-meta">
              <span class="d-meta-left">{headerLeft(props.header())}</span>
              {/* En lang dato brytes; sidetallet står alltid helt. */}
              <span class="d-meta-right">
                <Show when={props.header().date.trim()}>
                  {(date) => <span class="d-date">{date()} · </span>}
                </Show>
                <span class="d-pageno">{t("delivery.page", { n })}</span>
              </span>
            </div>
            <div class="d-body" ref={body} />
          </div>,
        );
        return { page, body };
      });
      flush();
      return made;
    });
    laid = view.revision;
    props.onReady?.(host.childElementCount);
  }

  // Satt fra sidene deles, så forhåndsvisningen, målingen og utskriften bryter radene likt.
  const webkitgtk = !inWeb && navigator.userAgent.includes("Linux");
  return <div class={webkitgtk ? "d-pages d-webkitgtk" : "d-pages"} ref={host} />;
}
