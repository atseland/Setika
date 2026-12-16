// Safe Exam Browser (docs/webapp.md «Safe Exam Browser»). Bare webappen kjører der.

/** Kjører siden i SEB? SEB setter `window.SafeExamBrowser` ved dokumentstart. */
export const inSeb = () => "SafeExamBrowser" in globalThis;
