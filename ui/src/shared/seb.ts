// Safe Exam Browser (docs/webapp.md «Safe Exam Browser»). Bare webappen kjører der.

/**
 * Kjører siden i SEB? Den moderne WebView-en setter `window.SafeExamBrowser` ved dokumentstart.
 * Den gamle gjør det ikke, men begge legger «SEB/» til user agent.
 */
export const inSeb = () => "SafeExamBrowser" in globalThis || / SEB\/\d/.test(navigator.userAgent);

type SebApi = { security?: { configKey?: string; updateKeys?: (done: () => void) => void } };

/**
 * De første 8 tegnene av `configKey` (KR2): SHA-256 av sidens adresse og `.seb`-filens Config Key,
 * som eksamensvakten sammenligner med `sh seb/kontrollkode.sh`. SEB fyller den først etter `updateKeys` (macOS); `null` utenfor SEB
 * eller når SEB ikke har nøkkelen.
 */
export function sebConfigKey(): Promise<string | null> {
  const api = () => (globalThis as { SafeExamBrowser?: SebApi }).SafeExamBrowser?.security;
  const read = () => api()?.configKey?.slice(0, 8) || null;
  const security = api();
  if (typeof security?.updateKeys !== "function") return Promise.resolve(read());
  return new Promise((done) => security.updateKeys?.(() => done(read())));
}
