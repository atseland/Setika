// Safe Exam Browser (docs/webapp.md «Safe Exam Browser»). Bare webappen kjører der.

/**
 * Kjører siden i SEB? Den moderne WebView-en setter `window.SafeExamBrowser` ved dokumentstart.
 * Den gamle gjør det ikke, men begge legger «SEB/» til user agent.
 */
export const inSeb = () => "SafeExamBrowser" in globalThis || / SEB\/\d/.test(navigator.userAgent);
