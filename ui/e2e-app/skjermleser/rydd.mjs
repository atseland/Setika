// Etter skjermlesertestene (og før dem, for å rydde etter en kjøring som døde): stopp VoiceOver hvis det
// er prosessen testen selv startet, og ikke ellers. Testen noterer PID og starttidspunkt i
// `<git-common-dir>/testkjor/voiceover.pid` sammen med den gamle verdien til velkomstskjermnøkkelen
// (se tilstand.mjs); her stoppes bare en prosess som fortsatt er VoiceOver med
// akkurat det starttidspunktet. Aldri søk på navn eller kommandolinje, aldri `killall`/`pkill`.
// En VoiceOver som kjører uten noterte PID-er er brukerens egen og røres ikke.
//
// Feiler (kode 1) hvis tilstanden ikke lar seg avgjøre eller VoiceOver ikke gikk av (F7).
import { pidFile } from "./laas.mjs";
import { alive, isVoiceOver, startTime, stopVoiceOverPid, voiceOverPids } from "./prosess.mjs";
import { readRecord, restoreAndClear } from "./tilstand.mjs";

if (process.platform !== "darwin") process.exit(0);

function fail(message) {
  console.error(`rydd: ${message}`);
  process.exit(1);
}

// Avgjør først at tilstanden kan leses; `pgrep` som feiler skal ikke tolkes som «VoiceOver er av».
try {
  voiceOverPids();
} catch (error) {
  fail(
    `kan ikke avgjøre om VoiceOver kjører (${error.message}). Sjekk med ⌘F5 og Aktivitetsmonitor.`,
  );
}

let ours = null;
try {
  ours = readRecord();
} catch (error) {
  fail(
    `kan ikke lese ${pidFile()} (${error.message}); fjern den for hånd, sjekk at VoiceOver er av (⌘F5), og at «doNotShowSplashScreen» i com.apple.VoiceOverTraining er slik du vil ha den.`,
  );
}

/** Kjører VoiceOver-prosessen testen startet? `ps` som feiler, gir en melding, ikke «nei» (E67). */
function stillOurs(record) {
  try {
    return (
      !!record.pid &&
      alive(record.pid) &&
      isVoiceOver(record.pid) &&
      startTime(record.pid) === record.startTime
    );
  } catch (error) {
    return fail(`kan ikke avgjøre om VoiceOver (pid ${record.pid}) kjører (${error.message}).`);
  }
}

if (ours) {
  if (stillOurs(ours)) {
    console.error(
      `rydd: stopper VoiceOver (pid ${ours.pid}) som testen startet og ikke fikk avsluttet.`,
    );
    if (!stopVoiceOverPid(ours.pid)) {
      fail(`VoiceOver (pid ${ours.pid}) lot seg ikke stoppe. Slå den av med ⌘F5.`);
    }
  }
  try {
    // Velkomstskjermnøkkelen settes tilbake til det den var før testen (slettes hvis den ikke fantes).
    restoreAndClear(ours);
  } catch (error) {
    fail(error.message);
  }
}

const others = voiceOverPids();
console.log(
  others.length > 0
    ? `rydd: VoiceOver kjører (pid ${others.join(", ")}); den er ikke startet av testen og er ikke rørt.`
    : "rydd: VoiceOver er av.",
);
