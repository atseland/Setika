// Kjeglesnitt: kommandoene i crates/setika-api/src/render/conic.rs.
import { call } from "./transport";
export type { ConicInfo } from "../generated/dto";

export const conicApi = {
  form: (id: number, general: boolean) => call("conic_form", { id, general }),
};
