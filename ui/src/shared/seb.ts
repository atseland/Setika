// Safe Exam Browser (docs/webapp.md «Safe Exam Browser»). Bare webappen kjører der.

/**
 * Kjører siden i SEB? Den moderne WebView-en setter `window.SafeExamBrowser` ved dokumentstart.
 * Den gamle gjør det ikke, men begge legger «SEB/» til user agent.
 */
export const inSeb = () => "SafeExamBrowser" in globalThis || / SEB\/\d/.test(navigator.userAgent);

type SebApi = { security?: { configKey?: string; updateKeys?: (done: () => void) => void } };

/** Så ofte, og så lenge, det sees etter SEBs nøkler når de ikke finnes ennå. */
const LOOK_MS = 100;
const GIVE_UP_MS = 60_000;

/**
 * De første 8 tegnene av `configKey` (KR2): SHA-256 av sidens adresse og `.seb`-filens Config Key,
 * som eksamensvakten sammenligner med `sh seb/kontrollkode.sh`. SEB for Windows lager
 * `SafeExamBrowser.security` først en stund etter at siden har startet (2,5 s i SEB 3.10.3, #119), og
 * SEB for macOS fyller nøkkelen først en stund etter `updateKeys`. Derfor sees det etter nøkkelen
 * selv. Funksjonen `updateKeys` får, er ikke til å stole på: SEB for macOS tar bare imot navnet på
 * den og kaller den globalt, så en lokal funksjon blir aldri kalt (3.7.2). `null` utenfor SEB, eller
 * når SEB ikke har nøkkelen.
 */
export function sebConfigKey(): Promise<string | null> {
  const until = Date.now() + GIVE_UP_MS;
  let asked = false;
  return new Promise((done) => {
    const look = () => {
      const security = (globalThis as { SafeExamBrowser?: SebApi }).SafeExamBrowser?.security;
      if (!asked && typeof security?.updateKeys === "function") {
        asked = true;
        security.updateKeys(() => {});
      }
      const key = security?.configKey?.slice(0, 8) || null;
      if (key || Date.now() >= until) return done(key);
      setTimeout(look, LOOK_MS);
    };
    look();
  });
}
