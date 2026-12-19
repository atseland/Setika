// Sidene i PDF-en (docs/besvarelse.md, D341). Besvarelsesflaten (AnswerSheet.tsx) viser det samme
// uten sider; her deles det i faste A4-bokser med topptekst på hver (K11), og det er denne kopien som
// skrives ut. Sidene deles her, ikke av webviewen: WebKit har ikke sidemarg-bokser
// (@page-topptekst), og en fast topptekst er ikke til å stole på i både WebKit og WebView2.
//
// Innholdet bygges som blokker med de samme bladene som flaten (AnswerParts.tsx). En oppgave og en
// deloppgave er en samlet blokk som holdes på én side når den får plass (`keepTogether` i
// answers/paginate.ts); en oppgave som er høyere enn en side, deles mellom deloppgavene, og først
// en deloppgave som alene er høyere enn en side, deles inne i seg: mellom radene, tabellradene og
// kodelinjene. En overskrift står aldri alene nederst på en side. En rad som er bredere enn plassen,
// krympes (aldri klippes), og det samme gjør en blokk som alene er høyere enn en side.
import {
  createEffect,
  createRoot,
  flush,
  For,
  getOwner,
  onCleanup,
  runWithOwner,
  Show,
} from "solid-js";
import { Portal, type JSX } from "@solidjs/web";
import type {
  DeliveryHeader,
  DeliveryImage,
  DeliveryTask,
  DeliveryView,
} from "../../generated/dto";
import { EngineFailure, inWeb } from "../../backend/transport";
import { t } from "../../i18n";
import { answerPicture } from "../../space/snapshot";
import { answerImageUrl, pythonImageUrl } from "../../answers/pythonImages";
import { printing } from "../../answers/delivery";
import { keepTogether } from "../../answers/paginate";
import { answerLines } from "../../answers/answerText";
import { AnswerPieces, Picture, PythonCode, PythonRun, RowView, SheetPart } from "./AnswerParts";
import "../../styles/delivery.css";

interface Block {
  node: HTMLElement;
  /** En samlet blokk (oppgave, deloppgave): delene den deles i når den ikke får plass på en side. */
  parts?: Block[];
  /** Starter på en ny side (en ny oppgave, vedlegget). */
  newPage?: boolean;
  /** En overskrift: står ikke alene nederst på en side. */
  keep?: boolean;
}

const el = (node: JSX.Element) => node as HTMLElement;

/** «Kandidat 123 · Matematikk 1T» til venstre i toppteksten; tomme felt utelates. */
export function headerLeft(header: DeliveryHeader): string {
  const candidate = header.candidate.trim();
  return [candidate && t("delivery.candidateOnPage", { candidate }), header.subject.trim()]
    .filter(Boolean)
    .join(" · ");
}

/** En samlet blokk av `parts`, i den rekkefølgen de står. */
function group(parts: Block[], newPage = false): Block {
  const node = document.createElement("div");
  node.className = "d-group";
  node.append(...parts.map((part) => part.node));
  return { node, parts, newPage };
}

const heading = (node: JSX.Element): Block => ({ node: el(node), keep: true });

/** Linjene i et tekstsvar, hver som egen blokk; en formel deles aldri. */
const paragraphs = (text: string): Block[] =>
  answerLines(text.replace(/\s+$/, "")).map((pieces) => ({
    node: el(<p class="d-answer">{pieces.length ? <AnswerPieces pieces={pieces} /> : " "}</p>),
  }));

/** Bildene hentet før sidene deles: `data:`-adressen, eller `null` når bildet ikke kan vises. */
interface Loaded {
  space: Map<DeliveryTask["sections"][number], string>;
  images: Map<string, string | null>;
}

function images(list: DeliveryImage[], loaded: Loaded): Block[] {
  if (!list.length) return [];
  return [
    {
      node: el(
        <div class="d-images">
          <For each={list}>
            {(image) => (
              <Picture image={image} src={loaded.images.get(image.id) ?? null} class="d-post" />
            )}
          </For>
        </div>,
      ),
    },
  ];
}

function attachments(
  task: DeliveryTask,
  letter: string | null,
  letterAt: (row: number) => string | null,
  loaded: Loaded,
): Block[] {
  const blocks: Block[] = [];
  if (task.sheet) {
    const cells = task.sheet.filter((cell) => letterAt(cell.row) === letter);
    const charts = task.charts.filter((chart) => letterAt(chart.row) === letter);
    if (cells.length || charts.length)
      blocks.push({ node: el(<SheetPart cells={cells} charts={charts} />) });
    else if (letter === null && !task.sheet.length)
      blocks.push({
        node: el(
          <p class="d-answer">
            {t("answers.sheet")} · {t("answers.emptyAttachment")}
          </p>,
        ),
      });
  }
  const programs = task.python;
  if (programs && letter === null && !programs.length)
    blocks.push({
      node: el(
        <p class="d-answer">
          {t("answers.python")} · {t("answers.emptyAttachment")}
        </p>,
      ),
    });
  const program = programs?.find((p) => p.letter === letter);
  if (program) {
    blocks.push({ node: el(<PythonCode code={program.code} />) });
    const output = program.output;
    if (output)
      blocks.push({
        node: el(
          <PythonRun
            program={program}
            output={output}
            picture={(image) => loaded.images.get(image.id) ?? null}
          />,
        ),
      });
  }
  return blocks;
}

function taskBlock(task: DeliveryTask, loaded: Loaded, hideUnanswered: boolean): Block {
  const markers = [...task.markers].reverse();
  const letterAt = (row: number) => markers.find(([r]) => r <= row)?.[1] ?? null;
  const parts: Block[] = [
    heading(<h2 class="d-task">{task.name}</h2>),
    ...images(task.images, loaded),
    ...attachments(task, null, letterAt, loaded),
  ];
  for (const section of task.sections) {
    const letter = section.letter;
    const rows = section.rows.filter((row) => row.included);
    const answered = section.answer.trim() !== "";
    const own: Block[] = [];
    if (letter) {
      own.push(heading(<h3 class="d-letter">{letter})</h3>));
      own.push(...attachments(task, letter, letterAt, loaded));
    }
    if (rows.length || section.figure) {
      const name = letter ? t("answers.figure", { letter }) : t("answers.figureFirst");
      own.push({
        node: el(
          <div class="d-work">
            <div class="d-rows" data-split>
              <For each={rows}>{(row) => <RowView row={row.row} surface={row.surface} />}</For>
            </div>
            <Show when={section.figure}>
              {(svg) => (
                <div class="d-aside" data-aside>
                  <div
                    class="d-figure"
                    role="img"
                    aria-label={name}
                    // oxlint-disable-next-line solid/no-innerhtml -- SVG-en lages av motoren (setika-api/src/render/svg.rs), som escaper all tekst.
                    innerHTML={svg()}
                  />
                </div>
              )}
            </Show>
          </div>,
        ),
      });
    }
    const space = loaded.space.get(section);
    if (space)
      own.push({
        node: el(
          <div class="d-space">
            <img
              src={space}
              alt={t("answers.spaceImage", { letter: letter ? `${letter})` : "" })}
            />
          </div>,
        ),
      });
    own.push(...images(section.images, loaded));
    // Delen uten bokstav mangler aldri svar; i løsningsforslaget kan læreren slå «(ikke besvart)»
    // av (E38 (10)).
    const unanswered = !answered && letter !== null && !hideUnanswered;
    if (answered || unanswered) {
      own.push(heading(<h4 class="d-sub">{t("answers.textAnswer")}</h4>));
      if (answered) own.push(...paragraphs(section.answer));
      else own.push({ node: el(<p class="d-answer d-missing">{t("delivery.notAnswered")}</p>) });
    }
    // Delen uten bokstav uten rader og svar har ingenting å vise.
    if (own.length) parts.push(group(own));
  }
  for (const orphan of task.orphans) {
    parts.push(
      group([
        heading(<h3 class="d-orphan">{t("answers.orphan", { letter: orphan.letter })}</h3>),
        ...paragraphs(orphan.text),
      ]),
    );
  }
  return group(parts, true);
}

/** CAS-loggen som vedlegg (Q8): hele loggen per oppgave, også radene som er ute (○). */
function logBlocks(view: DeliveryView): Block[] {
  const blocks: Block[] = [
    { node: el(<h2 class="d-task">{t("delivery.appendix")}</h2>), newPage: true, keep: true },
  ];
  for (const task of view.tasks) {
    blocks.push(heading(<h3 class="d-log-task">{task.name}</h3>));
    for (const row of task.log)
      blocks.push({
        node: el(
          <div class="d-log">
            <RowView row={row.row} surface={row.surface} />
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
    '1em "Lete Sans Math"',
    '1em "Atkinson Hyperlegible Next"',
    // Variablene i formlene (`d-variable`).
    'italic 1em "Atkinson Hyperlegible Next"',
    'bold 1em "Atkinson Hyperlegible Next"',
  ];
  await Promise.all(fonts.map((font) => document.fonts.load(font).catch(() => undefined)));
  await document.fonts.ready;
}

const tooWide = (row: HTMLElement) => row.scrollWidth > row.clientWidth + 1;

/**
 * Få radene og formlene i tekstsvarene i `node` innenfor plassen; de klippes aldri. Er en rad for
 * bred ved siden av figuren, flyttes figuren under radene, og det som ennå er for bredt, krympes
 * til det får plass.
 */
function fitWidth(node: HTMLElement) {
  // WebKit bytter ellers x med matematisk kursiv-𝑥 før PDF-skriften velges.
  for (const mi of node.querySelectorAll(
    ".d-math mi:not([mathvariant]), .ta-math mi:not([mathvariant])",
  )) {
    if (/^[a-zA-Z]$/.test(mi.textContent)) {
      mi.setAttribute("mathvariant", "normal");
      mi.classList.add("d-variable");
    }
  }
  const rows = () => [...node.querySelectorAll<HTMLElement>(".d-row")];
  for (const work of node.matches(".d-work")
    ? [node]
    : node.querySelectorAll<HTMLElement>(".d-work")) {
    if (
      work.querySelector(".d-figure") &&
      [...work.querySelectorAll<HTMLElement>(".d-row")].some(tooWide)
    )
      work.classList.add("d-stacked");
  }
  for (const row of rows()) {
    if (!tooWide(row) || row.clientWidth === 0) continue;
    // WebKit har en minste skriftstørrelse for MathML ved CSS-zoom. Mål ved full størrelse og
    // skaler hele raden, også indeksene. Bredden måles med `max-content`, så barna (flex og
    // MathML) ikke krymper mot en smal rad.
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
  // En formel i et tekstsvar brytes ikke; er den bredere enn linja, krympes den som en rad.
  const answers = node.matches(".d-answer") ? [node] : node.querySelectorAll(".d-answer");
  for (const answer of answers) {
    const available = answer.clientWidth;
    if (available === 0) continue;
    for (const math of answer.querySelectorAll<HTMLElement>(".ta-math")) {
      math.style.display = "inline-block";
      const width = math.scrollWidth + 2;
      if (width <= available) {
        math.style.display = "";
        continue;
      }
      const scale = available / width;
      math.style.width = width + "px";
      math.style.verticalAlign = "top";
      math.style.transformOrigin = "top left";
      math.style.transform = `scale(${scale})`;
      math.style.marginRight = -(1 - scale) * width + "px";
      math.style.marginBottom = -(1 - scale) * math.offsetHeight + "px";
    }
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
      let last = body.lastElementChild;
      last instanceof HTMLElement && last.dataset.keep;
      last = body.lastElementChild
    ) {
      last.remove();
      carried.unshift(last);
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
    if (block.parts) {
      const height = block.node.getBoundingClientRect().height;
      const place = keepTogether(false, height, body.clientHeight, onlyHeadings());
      block.node.remove();
      if (place === "next") {
        nextPage();
        body.append(block.node);
        if (!overflows()) continue;
        block.node.remove();
      }
      // Høyere enn en side: delene legges ut hver for seg.
      for (const part of [...block.parts].reverse()) queue.push(part);
      continue;
    }
    // Del blokken: det som får plass, står her, og resten kommer først i køen.
    const rest = splitChildren(block, overflows);
    if (rest) {
      queue.push(rest);
      continue;
    }
    block.node.remove();
    if (!onlyHeadings()) {
      nextPage();
      queue.push(block);
      continue;
    }
    // Høyere enn en hel side: krymp den.
    body.append(block.node);
    shrinkToFit(block.node, overflows);
  }
}

/**
 * La så mange barn av `data-split` som får plass stå i blokken (minst ett), og gi resten som en ny
 * blokk med samme oppbygning. Det som står ved siden av (`data-aside`), står bare i første del; en
 * figur ved siden av holder plassen sin i fortsettelsen, så radene brytes likt. Gir `undefined` når
 * ikke ett eneste barn får plass.
 */
function splitChildren(block: Block, overflows: () => boolean): Block | undefined {
  const list = block.node.querySelector("[data-split]");
  if (!list) return undefined;
  const moved: Element[] = [];
  const take = () => {
    const last = list.lastElementChild as Element;
    last.remove();
    moved.unshift(last);
  };
  while (overflows() && list.childElementCount > 1) take();
  // En kodelinje eller utskriftslinje som alene er høyere enn plassen, deles mellom tegn. Bare ren
  // tekst deles slik, aldri en formel.
  const last = list.lastElementChild;
  let cut = false;
  if (overflows() && last?.matches("li, pre") && !last.childElementCount) {
    const full = last.textContent;
    let fits = 0;
    let low = 1;
    let high = full.length - 1;
    while (low <= high) {
      const mid = (low + high) >> 1;
      last.textContent = full.slice(0, mid);
      if (overflows()) high = mid - 1;
      else {
        fits = mid;
        low = mid + 1;
      }
    }
    last.textContent = full.slice(0, fits || full.length);
    if (fits) {
      const tail = last.cloneNode(false) as Element;
      tail.textContent = full.slice(fits);
      // Fortsettelsen av en nummerert linje får ikke nytt nummer.
      tail.classList.add("d-cont");
      moved.unshift(tail);
      cut = true;
    }
  }
  // En overskrift eller et tabellhode står ikke alene nederst.
  while (list.childElementCount > 1 && list.lastElementChild?.matches("h4, .d-columns")) take();
  if (!moved.length || overflows()) {
    list.append(...moved);
    return undefined;
  }
  const rest = block.node.cloneNode(true) as HTMLElement;
  const restList = rest.querySelector("[data-split]") as Element;
  // Tabellen fortsetter med hodet sitt.
  const columns = [...list.querySelectorAll(":scope > .d-columns")].pop();
  if (columns && moved[0].matches(".d-cells:not(.d-columns)"))
    moved.unshift(columns.cloneNode(true) as Element);
  restList.replaceChildren(...moved);
  if (restList instanceof HTMLOListElement)
    restList.start = (list as HTMLOListElement).start + list.childElementCount - (cut ? 1 : 0);
  const stacked = rest.classList.contains("d-stacked");
  for (const aside of rest.querySelectorAll("[data-aside]")) {
    const figure = aside.querySelector(".d-figure");
    if (figure && !stacked) {
      figure.replaceChildren();
      figure.className = "d-figure d-figure-space";
      figure.setAttribute("aria-hidden", "true");
      figure.removeAttribute("role");
    } else aside.remove();
  }
  return { node: rest };
}

/** Krymp `node` til siden ikke lenger flyter over. */
function shrinkToFit(node: HTMLElement, overflows: () => boolean) {
  let zoom = Number(node.style.zoom || 1);
  while (overflows() && zoom > 0.2) {
    zoom *= 0.9;
    node.style.zoom = String(zoom);
  }
}

/** Hent og dekod et bilde; `null` når PNG-en ikke lar seg vise. */
async function decoded(url: string): Promise<string | null> {
  const picture = new Image();
  picture.src = url;
  return picture.decode().then(
    () => url,
    () => null,
  );
}

export default function DeliveryPages(props: {
  view: DeliveryView;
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
    if (view.revision === laid) return props.onReady?.(host.childElementCount);
    const mine = ++run;
    await fontsLoaded();
    const loaded: Loaded = { space: new Map(), images: new Map() };
    for (const task of view.tasks) {
      for (const section of task.sections) {
        if (!section.spaceFigure) continue;
        if (mine !== run) return;
        const url = await answerPicture(task.source, section.letter, task.camera);
        loaded.space.set(section, url);
      }
      // Bildepostene og figurene fra Python-kjøringene, også i oppgaver som ikke er valgt.
      const posts = [
        ...task.images.map((image) => ({ image, letter: null as string | null })),
        ...task.sections.flatMap((s) => s.images.map((image) => ({ image, letter: s.letter }))),
      ];
      for (const { image, letter } of posts) {
        if (mine !== run) return;
        loaded.images.set(
          image.id,
          await decoded(await answerImageUrl(task.source, letter, image.id)),
        );
      }
      for (const program of task.python ?? []) {
        for (const image of program.images) {
          if (mine !== run) return;
          try {
            const url = await pythonImageUrl(task.source, program.letter, image.id);
            loaded.images.set(image.id, await decoded(url));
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
          ...view.tasks.map((task) => taskBlock(task, loaded, view.unansweredHidden)),
          ...(view.casLogAttached ? logBlocks(view) : []),
        ];
        return { owner: getOwner(), blocks };
      }),
    );
    // I Solid 2 er dynamisk tekst og formler ikke satt inn før køen er kjørt; sidedelingen måler
    // høyden, så innholdet må stå der først (D6 i fase1-funn.md). `flush()` kalles utenfor roten.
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
    // Bildene er dekodet før; vent til de står i sidene, så utskriften har dem.
    await Promise.all(
      [...host.querySelectorAll("img")].map((img) => img.decode().catch(() => undefined)),
    );
    if (mine !== run) return;
    laid = view.revision;
    props.onReady?.(host.childElementCount);
  }

  // Satt fra sidene deles, så målingen og utskriften bryter radene likt.
  const webkitgtk = !inWeb && navigator.userAgent.includes("Linux");
  return <div class={webkitgtk ? "d-pages d-webkitgtk" : "d-pages"} ref={host} />;
}

/** Kopien av sidene som skrives ut ved «Eksporter PDF …», utenfor appen (`delivery.css`). */
export function DeliveryPrint() {
  return (
    <Show when={printing()} keyed>
      {(job) => (
        <Portal>
          {/* Bare for utskriften: skjermlesere har innholdet i besvarelsen. */}
          <div class="delivery-print" aria-hidden="true">
            <DeliveryPages
              view={job.view}
              header={() => job.view.header}
              onReady={job.ready}
              onFailed={job.failed}
            />
          </div>
        </Portal>
      )}
    </Show>
  );
}
