// Kommandoene for hjelp og autoforslag (crates/skolecas-api/src/commands_help.rs). Plasser i
// tekster er i UTF-16-enheter, som i `string`.
import type { Language } from "../i18n";
import { call } from "./transport";
import { CATEGORIES } from "../generated/dto";
import type {
  Category,
  Completion,
  CompletionContext,
  CompletionSuggestion as Suggestion,
  Example,
  Field,
  Help,
  HelpItem,
  PreparedExample,
  SignatureHint,
} from "../generated/dto";
export { CATEGORIES };
export type {
  Category,
  Completion,
  CompletionContext,
  Example,
  Field,
  Help,
  HelpItem,
  PreparedExample,
  SignatureHint,
  Suggestion,
};

export const helpApi = {
  complete: (text: string, caret: number, context: CompletionContext) =>
    call("help_complete", { text, caret, context }),
  command: (name: string, language: Language) => call("help_command", { name, language }),
  list: (query: string, category: Category | null, language: Language) =>
    call("help_list", { query, category, language }),
  commandAt: (text: string, caret: number) => call("help_command_at", { text, caret }),
  example: (id: string, index: number, field: Field, language: Language, fromLastRow: boolean) =>
    call("help_example", { id, index, field, language, from_last_row: fromLastRow }),
};
