export const root: string;
export const sourceDir: string;
export const generatedFile: string;
export function mathml(latex: string, display?: boolean): string;
export function inline(text: string): string;
export function loadHelp(options: {
  links: { page: (id: string) => string; command: (id: string) => string };
  headingOffset?: number;
  from?: string;
}): { commands: unknown[]; pages: unknown[] };
export function answerHtml(shown: {
  answer: { sign: string; text: string; latex: string }[];
  note: string | null;
  error: string | null;
}): string;
