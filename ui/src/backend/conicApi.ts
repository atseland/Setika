// Kjeglesnitt: kommandoene i crates/skolecas-api/src/render/conic.rs.
import { call } from "./transport";
import type { ConicInfo } from "../generated/dto";
export type { ConicInfo };

export const conicApi = {
  form: (id: number, general: boolean) => call("conic_form", { id, general }),
};
