// Kommandoene for spor og konstruksjonsforklaringen
// (crates/setika-api/src/{render/trace,protocol}.rs).
import type { Language } from "../generated/contract";
import { call } from "./transport";
import type { TraceInfo, ProtocolStep, Protocol, ProtocolFormat } from "../generated/dto";
export type { TraceInfo, ProtocolStep, Protocol };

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
