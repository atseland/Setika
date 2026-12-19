// Kommandoene for egne verktøy (crates/setika-api/src/custom_tools.rs).
import { call } from "./transport";
import type { NewTool } from "../generated/dto";
export type { ToolPart, CustomTool, Shelves, Candidate, NewTool } from "../generated/dto";
import type { ToolScope as Scope } from "../generated/dto";
export type { ToolScope as Scope } from "../generated/dto";

export const customToolsApi = {
  list: () => call("customtool_list"),
  candidates: (outputs: number[]) => call("customtool_candidates", { outputs }),
  create: (tool: NewTool) => call("customtool_create", { ...tool }),
  update: (
    scope: Scope,
    name: string,
    changes: { newName?: string; help?: string; icon?: string },
  ) => call("customtool_update", { scope, name, ...changes }),
  move: (scope: Scope, name: string, delta: number) =>
    call("customtool_move", { scope, name, delta }),
  copy: (scope: Scope, name: string) => call("customtool_copy", { scope, name }),
  remove: (scope: Scope, name: string) => call("customtool_delete", { scope, name }),
  exportTools: (scope: Scope, names: string[]) => call("customtool_export", { scope, names }),
  importTools: (scope: Scope) => call("customtool_import", { scope }),
};
