// Webappen forstørrer hele siden med CSS-zoom på <html> (`setZoom` i backend/transport.ts). Da måler
// `getBoundingClientRect` og `window.innerWidth` i vinduets piksler, mens `left`, `top` og `maxHeight` settes i
// sidens egne. Den som plasserer noe etter et mål, deler målet på `pageZoom()`.

export const pageZoom = () => Number(document.documentElement.style.zoom) || 1;
