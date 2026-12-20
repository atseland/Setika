// Modulen Vite-pluginen `setika-hjelp` i vite.config.ts lager når appen bygges.
declare module "virtual:hjelp" {
  const guide: import("./types").Guide;
  export default guide;
}

// Adressen til chunken med hjelpen i bygget, `undefined` i dev.
declare module "virtual:hjelp-adresse" {
  const address: string | undefined;
  export default address;
}
