// Modulen Vite-pluginen `setika-hjelp` i vite.config.ts lager når appen bygges.
declare module "virtual:hjelp" {
  const guide: import("./types").Guide;
  export default guide;
}
