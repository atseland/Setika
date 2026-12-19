// Hvilke av dialogene for innstillinger, eksport, utskrift, eksamen og «Om Setika» som er framme.
import { createSignal } from "solid-js";
import { CUSTOM_TOOLS_ENABLED, EXAM_MODE_ENABLED } from "./flags";
import { inSeb } from "../shared/seb";

export type AppDialog =
  | "settings"
  | "export"
  | "print"
  | "examStart"
  | "examEnd"
  | "toolCreate"
  | "toolManage"
  | "animation"
  | "about";

export const [dialog, setDialog] = createSignal<AppDialog>();

/** Fanene i innstillingene og grafikkvisningene fanen «Grafikk» gjelder. */
export type SettingsTab = "general" | "calculation" | "graphics" | "python" | "reading";
export type SettingsView = "graphics" | "graphics2";

let wanted: { tab: SettingsTab; view?: SettingsView } | undefined;

/** Åpne innstillingene, på fanen `tab` (og for grafikkvisningen `view`) om den er gitt. */
export function openSettings(tab?: SettingsTab, view?: SettingsView) {
  wanted = tab ? { tab, view } : undefined;
  setDialog("settings");
}

/** Fanen den som åpnet innstillingene ba om. Leses én gang, når dialogen bygges. */
export function takeSettingsTab() {
  const found = wanted;
  wanted = undefined;
  return found;
}

const COMMANDS: AppDialog[] = [
  "settings",
  "export",
  "print",
  "examStart",
  "examEnd",
  "toolCreate",
  "toolManage",
  "animation",
  "about",
];

/** Menyvalg som åpner en dialog. `false` for andre valg. */
export function dialogCommand(id: string): boolean {
  // Eksamensmodus er bevisst avskrudd (brukerens beslutning 2026-12-07); `examEnd` virker som utgang.
  if (id === "examStart" && !EXAM_MODE_ENABLED) return false;
  // Egne verktøy er bevisst koblet ut (brukerens beslutning 2026-12-08); se CUSTOM_TOOLS_ENABLED.
  if ((id === "toolCreate" || id === "toolManage") && !CUSTOM_TOOLS_ENABLED) return false;
  // Safe Exam Browser kan ikke skrive ut: valget vises ikke, og ⌘P gjør ingenting (F1, 2026-12-19).
  if (id === "print" && inSeb()) return true;
  const found = COMMANDS.find((c) => c === id);
  if (found) setDialog(found);
  return found !== undefined;
}
