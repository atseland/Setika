// Meldingene fra motoren om filer som ikke kunne leses, eller kommer fra en nyere versjon.
import { api, type AppNotice } from "../backend/api";
import { t } from "../i18n";
import { fail } from "../state";
import { warnUser } from "../state/toast";

function text(notice: AppNotice): string {
  const params = {
    file: notice.file ?? "",
    copy: notice.movedTo ?? "",
    version: notice.version ?? "",
    tasks: notice.tasks ?? "",
  };
  return t(`appdata.${notice.kind}`, params);
}

/** Vis det motoren har å melde. Hver melding gis én gang. */
export async function showAppNotices(): Promise<void> {
  try {
    const found = await api.appNotices();
    if (found.length) warnUser(() => found.map(text).join(" "));
  } catch (reason) {
    fail(reason);
  }
}
