/**
 * Skal eksempelet settes inn i feltet hjelpen ble åpnet fra? Oppsettet til et eksempel skrives
 * som nye rader nederst, og en rad ser bare det som står over seg. Et eksempel med oppsett
 * settes derfor inn i raden nederst, under oppsettet, og ikke i en eldre rad.
 */
export function exampleGoesToOrigin(
  sameField: boolean,
  setupRows: number,
  originIsBottom: boolean,
) {
  return sameField && (setupRows === 0 || originIsBottom);
}
