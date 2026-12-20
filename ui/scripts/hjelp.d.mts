export const root: string;
export const sourceDir: string;
export const generatedFile: string;
export function mathml(latex: string, display?: boolean): string;
export function inline(text: string): string;
export function loadHelp(options: {
  links: { page: (id: string) => string; command: (id: string) => string };
  headingOffset?: number;
}): { commands: unknown[]; pages: unknown[] };
