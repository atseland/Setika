// Når motoren stopper: det som vises hentes på nytt, og webappen følger den nye motoren.
import {
  EngineNotRestarted,
  idle,
  inWeb,
  onEngineCrash,
  onEngineOrphans,
  onEngineReplaced,
  onEngineRescue,
  onEngineUnavailable,
  onHostFailure,
  webGeneration,
} from "../backend/transport";
import { createSignal } from "solid-js";
import type { TaskList } from "../generated/dto";
import type { OrphanOffer } from "../web/engine";
import { t } from "../i18n";
import { pauseAll } from "./animation";
import { fail } from "./fail";
import { reloadPreferences } from "./prefs";
import { followTasks, refresh } from "./snapshot";
import { warnUser } from "./toast";

onHostFailure(fail);

/** Korteste tid mellom to hentinger etter at motoren har stoppet en kommando. */
const RECOVER_MS = 2000;
let recovered = 0;

// Motoren har rullet tilbake det den holdt på med, så det som vises hentes på nytt. Feiler selve
// hentingen eller tegningen på samme måte, skal det ikke gå i ring.
onEngineCrash(() => {
  pauseAll();
  warnUser(() => t("engine.crashed"));
  if (inWeb) return followNewEngine();
  if (Date.now() - recovered < RECOVER_MS) return;
  recovered = Date.now();
  void refresh();
});

// Motoren i webappen lot seg ikke laste: det sies én gang, med hva eleven kan gjøre. Ingen ny motor
// kommer av seg selv, så «Du kan arbeide videre» ville vært galt.
onEngineUnavailable(() => warnUser(() => t("engine.unavailable")));

/** Webappen: grunnen en ny motor ikke kunne bygge opp kopien; spørsmålet står til eleven har svart. */
export const [rescue, setRescue] = createSignal<string>();
onEngineRescue(setRescue);

/**
 * Webappen: kopier fra faner som krasjet (`web/persist.ts`). Dialogen står til eleven har gjenopprettet,
 * lastet ned eller forkastet dem, eller sagt «ikke nå»; kopiene beholdes til hen har forkastet dem.
 */
export const [orphans, setOrphans] = createSignal<OrphanOffer>({ copies: [], removed: 0 });
onEngineOrphans((offer) => {
  setOrphans(offer);
  // Alt er borte uten at noe kan tilbys: si fra om grensene, ellers står ingenting i veien.
  if (offer.copies.length === 0 && offer.removed > 0)
    warnUser(() => t("web.keep.removed", { n: offer.removed }));
});
// Etter en gjenoppretting er motoren en ny, så det som vises hentes på nytt (ikke «noe gikk galt»).
// Kopien har egne appvalg og egen visning, så de hentes også.
onEngineReplaced(() => followNewEngine(reloadPreferences));

const restartFollowers = new Set<(tasks: TaskList) => void>();
/**
 * Webappen: `moved` kalles når en ny motor har gitt oppgavene nye id-er, med den nye listen, før
 * innholdet hentes (f.eks. svarutkast i `answers/answers.ts`).
 */
export function onEngineRestart(moved: (tasks: TaskList) => void) {
  restartFollowers.add(moved);
  return () => void restartFollowers.delete(moved);
}

/** Motoren (`webGeneration`) grensesnittet sist har hentet alt fra, og om det pågår nå. */
let followed = 0;
let following = false;
/** Pågår hentingen etter en ny motor? Det som vises, er da det samme dokumentet, ikke et nytt. */
export const followingEngine = () => following;
const followWaiters: (() => void)[] = [];
/** Lengste venting på at grensesnittet har fulgt en ny motor. */
const FOLLOW_GIVE_UP_MS = 30_000;
/**
 * Når grensesnittet har fulgt motoren som kjører nå: før det har kall med oppgave gamle id-er og avvises
 * («Oppgaven ble byttet»). Med en gang når det ikke er byttet motor (også i appen). Svarer den nye
 * motoren ikke innen 30 s, avvises ventingen med `EngineNotRestarted`, så den som venter, ikke skriver.
 */
export function engineFollowed(): Promise<void> {
  if (!following && webGeneration() === followed) return Promise.resolve();
  return new Promise((done, refuse) => {
    const timer = setTimeout(() => {
      followWaiters.splice(followWaiters.indexOf(waiter), 1);
      refuse(new EngineNotRestarted());
    }, FOLLOW_GIVE_UP_MS);
    const waiter = () => {
      clearTimeout(timer);
      done();
    };
    followWaiters.push(waiter);
  });
}
/** Hentinger på rad der motoren stoppet igjen underveis. */
let interrupted = 0;
/**
 * I webappen er motoren etter hver stopp en ny worker fra kopien, med andre oppgave-id-er og
 * kanskje uten det siste eleven gjorde (`web/engine.ts`), så oppgavene og innholdet hentes etter
 * hver ny motor. Én gang per motor: stoppet ga feil i alle kallene som ventet. Stopper motoren under
 * hentingen eller tegningen etterpå, prøves det én gang til; stopper den da også, gis det opp, for
 * det ville gått i ring.
 */
function followNewEngine(load: () => Promise<unknown> = refresh) {
  const engine = webGeneration();
  if (following || engine === followed) return;
  followed = engine;
  following = true;
  void followTasks()
    // Før innholdet hentes: det som venter på oppgavene, flyttes til de nye id-ene.
    .then((tasks) => {
      if (tasks) for (const moved of restartFollowers) moved(tasks);
    })
    .then(load)
    // Det som tegnes etter hentingen, hører med.
    .then(() => Promise.race([idle(), new Promise((done) => setTimeout(done, RECOVER_MS))]))
    .finally(() => {
      following = false;
      if (webGeneration() === followed) interrupted = 0;
      else if (++interrupted < 2) return followNewEngine(load);
      // Også når det gis opp: da kommer ingen ny henting, og det som venter, skal ikke henge.
      for (const done of followWaiters.splice(0)) done();
    });
}
