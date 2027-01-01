// «Om Setika»: versjon, NOTICE, Apache-lisensen og lisensene til skriftene og Python-delen.
// Apache 2.0 4(d) krever at NOTICE vises der appen viser tredjepartsmerknader; det er her.
// Tekstene leses fra filene i repoet (eneste kilde) og bakes inn når appen bygges.
import { createSignal, For, Show } from "solid-js";
import { version } from "../../../package.json";
import LICENSE from "../../../../LICENSE?raw";
import NOTICE from "../../../../NOTICE?raw";
import licenses from "../../generated/licenses.json";
import lete from "../../../../docs/lisenser/LeteSansMath-OFL.txt?raw";
import dyslexic from "../../../../docs/lisenser/OpenDyslexic-OFL.txt?raw";
import fontsTable from "../../../../docs/lisenser-skrifter.md?raw";
import pythonTable from "../../../../docs/lisenser-python.md?raw";
import { examLocked } from "../../state/exam";
import { t } from "../../i18n";
import { fail } from "../../state";
import { inApp, openLink, updateSettings, type UpdateSettings } from "../../backend/transport";
import Dialog from "../common/Dialog";

/** Lisenstekstene i `docs/lisenser/`, etter filnavn. */
const texts: Partial<Record<string, string>> = Object.fromEntries(
  Object.entries(
    import.meta.glob<string>("../../../../docs/lisenser/*.txt", {
      query: "?raw",
      import: "default",
      eager: true,
    }),
  ).map(([path, text]) => [path.slice(path.lastIndexOf("/") + 1), text]),
);

type Part = { name: string; license: string; text: string };

/** Radene i lisenstabellen i en av `docs/lisenser-*.md`: navn (1. kolonne), lisens (3.) og
 * lisensfilen (4., `lisenser/<fil>`). */
function parts(table: string): Part[] {
  const rows = table
    .split("\n")
    .filter((line) => line.startsWith("|"))
    .map((line) =>
      line
        .slice(1, -1)
        .split("|")
        .map((cell) => cell.trim().replaceAll("`", "")),
    );
  // Overskriftsraden og skillelinjen først.
  return rows.slice(2).map(([name, , license, file]) => {
    const text = texts[file.replace(/^lisenser\//, "")];
    // Tabellen viser til en lisensfil som mangler: en feil i repoet, ikke noe brukeren kan rette.
    if (text === undefined) throw new Error(`docs/${file}`);
    return { name, license, text };
  });
}

/** Adressen skallet godtar; den samme står i `src-tauri/src/lib.rs` (`STATEMENT_URL`). */
const STATEMENT_URL =
  "https://github.com/atseland/Setika/blob/main/docs/tilgjengelighetserklaering.md";

const groups = [
  { title: "about.fonts", parts: parts(fontsTable) },
  { title: "about.python", parts: parts(pythonTable) },
  {
    title: "about.libraries",
    parts: [
      { name: "Lete Sans Math", license: "OFL-1.1", text: lete },
      { name: "OpenDyslexic", license: "OFL-1.1", text: dyslexic },
      ...licenses.parts.map(({ name, license, indices, source }) => ({
        name,
        license,
        text: [source, ...indices.map((i) => licenses.texts[i])].join("\n\n"),
      })),
    ],
  },
] as const;

/** En adresse. Under eksamen og i eksamensprofilen bare som tekst; i appen åpner skallet den i nettleseren. */
function Link(props: { href: string }) {
  return (
    <Show when={!examLocked()} fallback={<span class="about-url">{props.href}</span>}>
      <a
        href={props.href}
        target="_blank"
        rel="noopener noreferrer"
        onClick={(event) => {
          if (!inApp) return;
          event.preventDefault();
          openLink(props.href).catch(fail);
        }}
      >
        {props.href}
      </a>
    </Show>
  );
}

/** Én linje fra NOTICE, med adressene som lenker. */
function NoticeLine(props: { line: string }) {
  // `split` med en gruppe gir annenhver tekst og adresse.
  const pieces = () => props.line.split(/(https:\/\/\S+)/);
  return (
    <p>
      <For keyed={false} each={pieces()}>
        {(piece, i) => (i % 2 ? <Link href={piece()} /> : <>{piece()}</>)}
      </For>
    </p>
  );
}

/** En sammenleggbar lisenstekst. Teksten kan rulles og få fokus med tastaturet. */
function LicenseText(props: { summary: string; text: string }) {
  return (
    <details class="about-license">
      <summary>{props.summary}</summary>
      <pre tabindex="0">{props.text}</pre>
    </details>
  );
}

export default function AboutDialog(props: { onClose: () => void }) {
  const lines = NOTICE.split("\n").filter((line) => line.trim() !== "");
  const [updates, setUpdates] = createSignal<UpdateSettings>();
  void updateSettings().then(setUpdates, fail);
  return (
    <Dialog
      title={t("about.title")}
      onCancel={props.onClose}
      closeLabel={t("about.close")}
      class="about-dialog"
    >
      <div class="wide-form">
        <p class="about-app">
          <strong>Setika</strong> {t("about.version", { version })}
          <br />
          {t("about.byline")}
        </p>
        {/* KR9 (docs/udir-krav.md): personvern på ett sted. Hver påstand er sjekket i docs/personvern.md. */}
        <section>
          <h3>{t("privacy.title")}</h3>
          <p>{t("privacy.cookies")}</p>
          <p>{t("privacy.tracking")}</p>
          <p>{t("privacy.ai")}</p>
          <p>{t("privacy.server")}</p>
          <p>{t("privacy.local")}</p>
          {/* KR16: bare i bygg med automatisk oppdatering (docs/personvern.md). */}
          <Show when={updates()?.configured}>
            <p>{t("privacy.update")}</p>
          </Show>
        </section>
        <section>
          <h3>{t("about.accessibility")}</h3>
          <p>
            {t("about.statement")} <Link href={STATEMENT_URL} />
          </p>
        </section>
        <section class="about-notice" aria-label={t("about.notice")}>
          <For each={lines}>{(line) => <NoticeLine line={line} />}</For>
        </section>
        <section>
          <h3>{t("about.license")}</h3>
          <LicenseText summary="Apache License 2.0" text={LICENSE} />
        </section>
        <section>
          <h3>{t("about.thirdParty")}</h3>
          <For each={groups}>
            {(group) => (
              <>
                <h4>{t(group.title)}</h4>
                <For each={group.parts}>
                  {(part) => (
                    <LicenseText summary={`${part.name}: ${part.license}`} text={part.text} />
                  )}
                </For>
              </>
            )}
          </For>
        </section>
        <div class="actions">
          <button type="button" class="tekstknapp primar" onClick={() => props.onClose()}>
            {t("common.close")}
          </button>
        </div>
      </div>
    </Dialog>
  );
}
