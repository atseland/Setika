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
 * `SafeExamBrowser.security` først en stund etter at siden har startet (2,5 s i SEB 3.10.3, #119), så
 * det sees etter den til den finnes; SEB for macOS fyller nøkkelen først etter `updateKeys`. `null`
 * utenfor SEB, eller når SEB ikke har nøkkelen.
 */
export function sebConfigKey(): Promise<string | null> {
  const api = () => (globalThis as { SafeExamBrowser?: SebApi }).SafeExamBrowser?.security;
  const read = () => api()?.configKey?.slice(0, 8) || null;
  const until = Date.now() + GIVE_UP_MS;
  return new Promise((done) => {
    const look = () => {
      const security = api();
      if (typeof security?.updateKeys === "function")
        return security.updateKeys(() => done(read()));
      if (security || Date.now() >= until) return done(read());
      setTimeout(look, LOOK_MS);
    };
    look();
  });
}
