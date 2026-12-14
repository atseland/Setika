// Kommandoene for spor, konstruksjonsforklaringen og navngitte perspektiver
// (crates/skolecas-api/src/{trace,protocol,perspectives}.rs).
import type { LayoutState } from "./prefsApi";
import type { Language } from "../generated/contract";
import { call } from "./transport";
import type {
  TraceInfo,
  ProtocolStep,
  Protocol,
  Perspective,
  PerspectiveScope,
  Perspectives,
  ProtocolFormat,
} from "../generated/dto";
export type { TraceInfo, ProtocolStep, Protocol, Perspective, PerspectiveScope, Perspectives };

export const traceApi = {
  info: () => call("trace_info"),
  clear: (id: number | null = null) => call("trace_clear", { id }),
  keep: (keep: boolean) => call("trace_keep", { keep }),
};

export const protocolApi = {
  read: () => call("protocol"),
  show: (step: number | null) => call("protocol_step", { step }),
  save: (format: ProtocolFormat, language: Language) =>
    call("export_protocol", { format, language }),
};

export const perspectiveApi = {
  list: () => call("perspectives"),
  save: (name: string, scope: PerspectiveScope, layout: LayoutState) =>
    call("perspective_save", { name, scope, layout }),
  delete: (name: string, scope: PerspectiveScope) => call("perspective_delete", { name, scope }),
};
