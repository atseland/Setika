// Filknappen i toppfeltet: dokumentnavn og status, og Arkiv-menyen med gruppene fra designet.
import { createSignal, Show } from "solid-js";
import type { AppDialog } from "../../state/commands";
import type { MenuAction } from "../../generated/contract";
import type { RecentFile } from "../../backend/api";
import { CUSTOM_TOOLS_ENABLED, EXAM_MODE_ENABLED } from "../../state/flags";
import { exam, examActive, examLocked, examRules, showLastLog } from "../../state/exam";
import {
  confirmDownload,
  documentDirty,
  downloadUnconfirmed,
  fileCommand,
  openDocument,
  recentFiles,
} from "../../document/files";
import { openHelp } from "../../cas/help";
import { openGuide } from "../../guide/state";
import { t, type Key } from "../../i18n";
import { safariTakesOpen, shortcut, type ShortcutId } from "../../shared/shortcuts";
import { documentState, fail } from "../../state";
import { inWeb } from "../../backend/transport";
import { fileAccess } from "../../web/files";
import ContextMenu, { type MenuItem, type MenuSection } from "../common/ContextMenu";
import { ariaBool } from "../../shared/aria";
import { inSeb } from "../../shared/seb";
import { openFeedback } from "../../shared/feedback";
import { inTao } from "../../web/tao";
import { Glyph } from "../common/Icon";

/** Én meny for to knapper: filnavnet og menyknappen helt til høyre (brukerens valg 2026-12-08). */
const [menu, setMenu] = createSignal<{ x: number; y: number; recent: RecentFile[] }>();

/** Åpne menyen under knappen; `right` legger den inntil høyre kant (menyen holdes inne i vinduet). */
async function show(button: HTMLElement, right = false) {
  // WebKit gir ikke knapper fokus ved klikk; det menyen åpner, skal gi fokus tilbake hit.
  button.focus();
  const box = button.getBoundingClientRect();
  setMenu({ x: right ? box.right : box.left, y: box.bottom + 4, recent: await recentFiles() });
}

/** Menyknappen (☰) ytterst til høyre i toppfeltet. Åpner samme meny som filnavnet. */
export function MenuButton() {
  return (
    <button
      type="button"
      class="ikonknapp"
      aria-label={t("filemenu.button")}
      title={t("filemenu.hint")}
      aria-haspopup="menu"
      aria-expanded={ariaBool(menu() !== undefined)}
      onClick={(e) => void show(e.currentTarget, true)}
    >
      <Glyph d="M4 7h16M4 12h16M4 17h16" />
    </button>
  );
}

export default function FileMenu() {
  const command = (id: MenuAction | AppDialog, label: Key, keys?: ShortcutId): MenuItem => ({
    label: t(label),
    run: () => fileCommand(id),
    shortcut: keys ? shortcut(keys) : undefined,
  });
  /** Mappen filen ligger i, så filer med samme navn kan skilles. */
  const folder = (path: string) => path.replace(/[/\\][^/\\]*$/, "");

  const sections = (recent: RecentFile[]): MenuSection[] => [
    {
      // Webappen tar ingen sikkerhetskopi og husker ingenting etter omlasting (R3 T3-C-3). Der
      // nettleseren lagrer rett til fila (File System Access), er «last ned» ikke lenger riktig.
      heading: inWeb ? t(fileAccess() ? "filemenu.webNoteFile" : "filemenu.webNote") : undefined,
      items: [
        // Chrome og Edge gir ikke Ctrl+N til siden (nytt nettleservindu), så webappen viser den ikke.
        command("new", "file.new", inWeb ? undefined : "new"),
        // Eksamensmodus og eksamensprofilen åpner ingen filer (motoren avviser også).
        ...(examRules().readFiles
          ? [command("open", "file.open", inWeb && safariTakesOpen() ? undefined : "open")]
          : []),
        command("save", "file.save", "save"),
        command("saveAs", "file.saveAs", "saveAs"),
        // Webappen uten File System Access: beskjeden om nedlastingen kan være borte (E36 (5)).
        ...(downloadUnconfirmed()
          ? [{ label: t("save.downloadConfirmMenu"), run: confirmDownload }]
          : []),
      ],
    },
    {
      heading: t("filemenu.recent"),
      items: recent.map((f) => ({
        label: t("file.recent", { name: f.name }),
        short: f.name,
        detail: folder(f.path),
        run: () => openDocument(f.path),
      })),
    },
    {
      items: [
        command("export", "prefs.menu.export", "export"),
        command("animation", "animation.menu"),
        // Safe Exam Browser kan ikke skrive ut; PDF-en av besvarelsen går gjennom «Eksporter PDF …».
        ...(inSeb() ? [] : [command("print", "prefs.menu.print", "print")]),
      ],
    },
    // Eksamensmodus i appen (D351). Webappen får eksamensprofilen fra adressen (`?profil=`) og har
    // ingen meny for den, så webappen uten profil er som før.
    ...(EXAM_MODE_ENABLED && !inWeb
      ? [
          {
            items: [
              examActive()
                ? command("examEnd", "prefs.menu.examEnd")
                : command("examStart", "prefs.menu.examStart"),
              ...(exam().log ? [{ label: t("exam.lastLog"), run: () => void showLastLog() }] : []),
            ],
          },
        ]
      : []),
    // Egne verktøy er koblet ut (brukerens beslutning 2026-12-08); se CUSTOM_TOOLS_ENABLED.
    ...(CUSTOM_TOOLS_ENABLED
      ? [
          {
            // Samme overskrift og valg som nederst i verktøypanelet.
            heading: t("tools.custom"),
            items: [
              command("toolCreate", "tools.menu.create"),
              command("toolManage", "tools.menu.manage"),
            ],
          },
        ]
      : []),
    {
      items: [
        command("settings", "prefs.menu.settings", "settings"),
        {
          label: t("file.help"),
          run: () => void openHelp(),
          shortcut: shortcut("help"),
        },
        { label: t("guide.menu"), run: () => openGuide() },
        // Ingen lenke ut av appen under eksamen, i eksamensprofilen (KR1), i Safe Exam Browser eller
        // i en TAO-prøve (KR15), som skal holde eleven inne i prøven.
        ...(examLocked() || inSeb() || inTao
          ? []
          : [{ label: t("feedback.menu"), run: () => void openFeedback().catch(fail) }]),
        command("about", "about.menu"),
      ],
    },
  ];

  const status = () => {
    return documentState().name !== null && !documentDirty()
      ? t("document.saved")
      : t("document.notSaved");
  };
  const name = () => documentState().name ?? t("document.untitled");

  return (
    <>
      <button
        type="button"
        class="filknapp"
        title={`${t("filemenu.hint")}. ${name()}. ${status()}`}
        aria-haspopup="menu"
        aria-expanded={ariaBool(menu() !== undefined)}
        onClick={(e) => void show(e.currentTarget)}
      >
        <span class="filtekst">
          <span class="visually-hidden">{t("file.menu")}: </span>
          <span class="filnavn">{name()}</span>
          <span class="filstatus">{status()}</span>
        </span>
        <Glyph small d="m6 9 6 6 6-6" />
      </button>
      <Show when={menu()}>
        {(m) => (
          <ContextMenu
            x={m().x}
            y={m().y}
            label={t("file.menu")}
            sections={sections(m().recent)}
            onClose={() => setMenu(undefined)}
          />
        )}
      </Show>
    </>
  );
}
