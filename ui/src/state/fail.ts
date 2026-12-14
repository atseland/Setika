import { EngineCrashed, logError, reasonText } from "../backend/transport";
import { t } from "../i18n";
import { warnUser } from "./toast";

/** Meld fra om noe som gikk galt, og loggfør det. */
export function fail(reason: unknown) {
  logError(reason);
  warnUser(() =>
    reason instanceof EngineCrashed
      ? reasonText(reason)
      : t("engine.failed", { reason: reasonText(reason) }),
  );
}
