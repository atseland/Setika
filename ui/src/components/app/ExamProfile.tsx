// Eksamensprofilen (KR1, KR2, KR10, KR11; docs/eksamensmodus.md «Eksamensprofil»): feltet øverst som
// viser eksamensvakten profilen, kandidatnummeret og SEBs kontrollkode, dialogen som ber om
// kandidatnummeret, og meldingen når adressen har en profil som ikke finnes.
import { createEffect, createSignal, onSettled, Show } from "solid-js";
import { call } from "../../backend/transport";
import { exam, refreshExam } from "../../state/exam";
import { engineFollowed, orphans } from "../../state/recovery";
import { fail } from "../../state";
import { errorText, t, type Key } from "../../i18n";
import { inSeb, sebConfigKey } from "../../shared/seb";
import { profileRefused, webProfile } from "../../web/profile";
import { taoRefused } from "../../web/tao";
import type { ExamProfile } from "../../generated/dto";
import type { EngineError } from "../../generated/dto";
import Dialog from "../common/Dialog";
import { ariaBool } from "../../shared/aria";

/** Profilens navn for eksamensvakten. */
export const profileName = (profile: ExamProfile) => t(`profile.${profile}` as Key);

/** SEBs kontrollkode (KR2), når siden kjører i SEB. */
const [sebKey, setSebKey] = createSignal<string | null>(null);
if (inSeb()) void sebConfigKey().then(setSebKey);
export { sebKey };

/** Profil, kandidatnummer og kontrollkode, i den rekkefølgen; det som mangler, utelates. */
export function ExamIdentity() {
  return (
    <>
      <Show when={exam().profile}>
        {(profile) => (
          <span class="exam-profile-name">
            {t("profile.label")}: <strong>{profileName(profile())}</strong>
          </span>
        )}
      </Show>
      <Show when={exam().candidate}>
        {(candidate) => <span>{t("profile.candidate", { n: candidate() })}</span>}
      </Show>
      <Show when={sebKey()}>
        {(key) => (
          <span>
            {t("seb.key")} <code class="seb-key">{key()}</code>
          </span>
        )}
      </Show>
    </>
  );
}

/** Feltet øverst i webappen med en eksamensprofil, eller i SEB, når eksamensmodus ikke er aktiv. */
function ProfileBar() {
  return (
    <div class="exam-profile" role="region" aria-label={t("profile.label")}>
      <ExamIdentity />
    </div>
  );
}

/** Kandidatnummeret eleven skrev, mens kopiene fra samme kandidat tilbys (KR11). */
let pending = "";
/** Nummeret skrives inn etter at kopiene er avgjort; eleven spørres ikke igjen imens. */
const [writing, setWriting] = createSignal(false);

async function writeCandidate(candidate: string) {
  const view = await call("delivery_view");
  // Er en kopi gjenopprettet, har den kandidatnummeret alt.
  if (!view.header.candidate) {
    await call("delivery_set_header", { ...view.header, candidate });
  }
  await refreshExam();
}

/**
 * Eleven blir bedt om kandidatnummeret når økten starter i en eksamensprofil (D352). Først tilbys
 * kopiene fra samme profil og samme kandidatnummer; nummeret skrives inn i besvarelsen når eleven
 * har tatt stilling til dem, så en gjenoppretting ikke stoppes av ulagret arbeid.
 */
function CandidateDialog() {
  const [candidate, setCandidate] = createSignal("");
  const [problem, setProblem] = createSignal<string>();
  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const value = candidate().trim();
    if (!value) return;
    const engine = await import("../../web/engine");
    pending = value;
    if (engine.offerExamCopies(value) > 0) return void setWriting(true);
    pending = "";
    try {
      await writeCandidate(value);
    } catch (reason) {
      setProblem(errorText((reason as { error?: EngineError }).error ?? (reason as EngineError)));
    }
  }
  return (
    <Dialog title={t("profile.candidateTitle")}>
      <form onSubmit={(event) => void submit(event).catch(fail)}>
        <p>{t("profile.candidateText")}</p>
        <label class="field-row">
          <span>{t("profile.candidateField")}</span>
          <input
            ref={(input) => queueMicrotask(() => input.focus())}
            type="text"
            class="field"
            required
            inputmode="numeric"
            autocomplete="off"
            spellcheck="false"
            aria-invalid={ariaBool(problem() !== undefined)}
            aria-describedby={problem() ? "candidate-error" : undefined}
            onInput={(e) => {
              setCandidate(e.currentTarget.value);
              setProblem(undefined);
            }}
          />
        </label>
        <Show when={problem()}>
          <p id="candidate-error" class="error" role="alert">
            {problem()}
          </p>
        </Show>
        <div class="actions">
          <button type="submit" class="tekstknapp primar" disabled={!candidate().trim()}>
            {t("profile.candidateOk")}
          </button>
        </div>
      </form>
    </Dialog>
  );
}

/** Adressen har en profil som ikke finnes: ingenting kan gjøres i denne fanen. */
function RefusedDialog(props: { title: string; reason: string }) {
  return (
    <Dialog title={props.title}>
      <p role="alert">{props.reason}</p>
    </Dialog>
  );
}

/** Alt eksamensprofilen viser; ingenting uten profil og utenfor SEB. */
export default function ExamProfileLayer() {
  const [started, setStarted] = createSignal(false);
  onSettled(() => void refreshExam().finally(() => setStarted(true)));
  // Kopiene er avgjort (gjenopprettet, forkastet eller «ikke nå»): skriv inn nummeret.
  createEffect(
    () => orphans().copies.length,
    (count) => {
      if (count > 0 || !pending) return;
      const value = pending;
      pending = "";
      // Etter «Gjenopprett» er motoren ny: kall med oppgave fra før avvises til grensesnittet har
      // fulgt den (#120). Kopien har nummeret, så det skrives da ikke inn igjen.
      void engineFollowed()
        .then(() => writeCandidate(value))
        .catch(fail)
        .finally(() => setWriting(false));
    },
  );
  const asking = () =>
    started() &&
    webProfile !== null &&
    exam().profile !== null &&
    !exam().candidate &&
    !writing() &&
    orphans().copies.length === 0 &&
    !profileRefused();
  return (
    <>
      <Show when={!exam().active && (exam().profile !== null || sebKey())}>
        <ProfileBar />
      </Show>
      <Show when={asking()}>
        <CandidateDialog />
      </Show>
      <Show when={profileRefused()}>
        {(reason) => <RefusedDialog title={t("profile.refusedTitle")} reason={reason()} />}
      </Show>
      {/* Prøven får ikke vise Setika (KR15, web/tao.ts): ingenting kan gjøres her. */}
      <Show when={taoRefused()}>
        {(reason) => <RefusedDialog title={t("tao.refusedTitle")} reason={reason()} />}
      </Show>
    </>
  );
}
