export const root: string;
export const sourceDir: string;
export const generatedFile: string;
export function mathml(latex: string, display?: boolean): string;
export function loadHelp(options: {
  links: {
    page: (id: string) => string;
    /** `null`: lenken står som kode (oppføringen har ingen side der). */
    command: (command: { id: string; slug: string; file: string | null }) => string | null;
  };
  headingOffset?: number;
  from?: string;
}): { commands: unknown[]; pages: unknown[] };
export function answerHtml(shown: {
  answer: { sign: string; text: string; latex: string }[];
  note: string | null;
  error: string | null;
}): string;
