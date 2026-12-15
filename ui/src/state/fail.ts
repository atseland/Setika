import { EngineCrashed, EngineUnavailable, logError, reasonText } from "../backend/transport";
import { t } from "../i18n";
import { warnUser } from "./toast";

/** Meld fra om noe som gikk galt, og loggfør det. */
export function fail(reason: unknown) {
  logError(reason);
  // Eleven har fått beskjed om at motoren ikke lot seg laste (`onEngineUnavailable`), én gang.
  if (reason instanceof EngineUnavailable) return;
  warnUser(() =>
    reason instanceof EngineCrashed
      ? reasonText(reason)
      : t("engine.failed", { reason: reasonText(reason) }),
  );
}
