// Norske forklaringer på de vanligste feilene for nybegynnere. Python skriver meldingene på engelsk;
// her kjennes de igjen og får en tittel og et råd. Ukjente feil får ingen forklaring, bare Pythons
// egen melding: en vag oversettelse er verre enn ingen.
import type { Key } from "../../i18n";
import type { PyError } from "../../python/runner";

export interface Explanation {
  title: Key;
  hint: Key | null;
  params: Record<string, string>;
  /** Navnet Python foreslår («Did you mean: …?»), hvis noen. */
  suggestion: string | null;
}

const said = (title: Key, hint: Key | null, params: Record<string, string> = {}) => ({
  title,
  hint,
  params,
});

const LOGIC: Record<string, string> = {
  og: "and",
  eller: "or",
  ikke: "not",
  ikkje: "not",
  "&&": "and",
  "||": "or",
};
/** Pythons egne ord: etter et av dem er `og` et vanlig navn, ikke et ord mellom to verdier. */
const KEYWORD =
  /^(?:and|as|assert|async|await|case|class|def|del|elif|else|except|finally|for|from|global|if|import|in|is|lambda|match|nonlocal|not|or|raise|return|type|while|with|yield)$/;
const STRING = /"""[^]*?"""|'''[^]*?'''|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'/g;

/** Ord og tegn der Python har et eget: `x > 0 og x < 3`, `x > 0 && x < 3`, `ikke x`, `x er 2`, `x mod 2`,
 *  `ellers:` (også uten kolon), og `else if` for `elif`.
 *  Et slikt ord ved siden av en verdi er alltid en syntaksfeil, så `og` som navn på en variabel
 *  gir ingen forklaring. Python selv foreslår `or` for både `og` og `er`. */
export function wordMistake(line: string) {
  const code = line.replace(STRING, '""').replace(/#.*/, "");
  const elseIf = /^\s*((?:else|ellers|elles)\s*(?:if|hvis|viss))\b/.exec(code);
  if (elseIf)
    return said("python.err.word", "python.err.elif.hint", { word: elseIf[1], python: "elif" });
  const other = /^\s*(ellers|elles)\s*(?::|$)/.exec(code);
  if (other) return otherwise(other[1]);
  const mod = /[\p{L}\p{N}_)\]]\s+mod\s+[\p{L}\p{N}_(]/u.test(code);
  // Bare i et vilkår: i `print(Hei og hopp)` er det hermetegnene som mangler, ikke `and`.
  if (!/^\s*(if|elif|while)\b|[<>]|[=!]=|\b(True|False)\b/.test(code)) return mod ? modulo : null;
  const tokens = code.match(/[\p{L}_][\p{L}\p{N}_]*|\d[\w.]*|""|&&|\|\||\S/gu) ?? [];
  const value = (token: string | undefined) =>
    token !== undefined && /^[\p{L}\p{N}_"]/u.test(token) && !KEYWORD.test(token);
  for (const [i, word] of tokens.entries()) {
    const before = value(tokens[i - 1]) || /^[)\]}]$/.test(tokens[i - 1] ?? "");
    if (word === "er" && before) return said("python.err.compare", "python.err.compare.hint");
    if (Object.hasOwn(LOGIC, word) && (before || (LOGIC[word] === "not" && value(tokens[i + 1]))))
      return logic(word);
  }
  return mod ? modulo : null;
}

const otherwise = (word: string) =>
  said("python.err.word", "python.err.elif.hint", { word, python: "else" });

const modulo = said("python.err.word", "python.err.mod.hint", { word: "mod", python: "%" });

/** Linjen over når innrykket på linje `row` (fra 1) bare er en følge av feilen der, ellers `null`. Etter
 *  `if x mod 2:` eller `ellers:` kjenner ikke Python igjen blokken, men eleven har rykket inn riktig. */
export function indentFollowsError(row: number, lines: string[], errors: Set<number>) {
  let above = row - 1;
  while (above > 0 && /^\s*(#|$)/.test(lines[above - 1])) above -= 1;
  const follows = above > 0 && (errors.has(above) || wordMistake(lines[above - 1]) !== null);
  return follows ? above : null;
}

const logic = (word: string) =>
  said("python.err.word", "python.err.logic.hint", { word, python: LOGIC[word] });

function syntax(detail: string, line: string) {
  if (/^(invalid syntax|expected ':')/.test(detail) && !/Maybe you meant/.test(detail)) {
    const word = wordMistake(line);
    if (word) return word;
  }
  if (/expected ':'/.test(detail)) return said("python.err.colon", "python.err.colon.hint");
  if (/was never closed/.test(detail))
    return said("python.err.unclosed", "python.err.unclosed.hint");
  if (/^unmatched /.test(detail) || /does not match opening parenthesis/.test(detail))
    return said("python.err.unmatched", "python.err.unmatched.hint");
  if (/unterminated (triple-quoted )?string literal/.test(detail))
    return said("python.err.string", "python.err.string.hint");
  if (/Perhaps you forgot a comma/.test(detail))
    return said("python.err.comma", "python.err.comma.hint");
  if (/Maybe you meant '==' /.test(detail))
    return said("python.err.compare", "python.err.compare.hint");
  return null;
}

function indentation(detail: string, line: string) {
  // `ellers` uten kolon er en gyldig linje for Python, så feilen kommer først på innrykket under
  // (`skolepy.py` peker på linjen med ordet).
  if (/unexpected indent/.test(detail)) {
    const word = wordMistake(line);
    if (word) return word;
  }
  if (/expected an indented block/.test(detail))
    return said("python.err.indentExpected", "python.err.indentExpected.hint");
  if (/unexpected indent/.test(detail))
    return said("python.err.indentUnexpected", "python.err.indentUnexpected.hint");
  if (/unindent does not match/.test(detail))
    return said("python.err.indentMismatch", "python.err.indentMismatch.hint");
  return null;
}

function match(error: PyError) {
  const { kind, detail, name } = error;
  switch (kind) {
    case "NameError":
    case "UnboundLocalError":
      // `ikke(x > 3)` er et kall for Python, så feilen er at navnet mangler.
      if (name === "ikke" || name === "ikkje") return logic(name);
      if (name === "ellers" || name === "elles") return otherwise(name);
      return name ? said("python.err.name", "python.err.name.hint", { name }) : null;
    case "SyntaxError":
      return syntax(detail, error.text ?? "");
    case "IndentationError":
      return indentation(detail, error.text ?? "");
    case "TabError":
      return said("python.err.tabs", "python.err.tabs.hint");
    case "TypeError":
      if (
        /can only concatenate str \(not "(int|float)"\) to str/.test(detail) ||
        /unsupported operand type\(s\) for \+: '(int|float)' and 'str'/.test(detail)
      )
        return said("python.err.strPlusNumber", "python.err.strPlusNumber.hint");
      return null;
    case "ValueError": {
      const notInt = /invalid literal for int\(\) with base 10: '(.*)'/.exec(detail);
      if (notInt) return said("python.err.notInt", "python.err.notInt.hint", { value: notInt[1] });
      const notFloat = /could not convert string to float: '(.*)'/.exec(detail);
      if (notFloat)
        return said("python.err.notFloat", "python.err.notFloat.hint", { value: notFloat[1] });
      return null;
    }
    case "ZeroDivisionError":
      return said("python.err.zero", "python.err.zero.hint");
    case "IndexError":
      return /index out of range/.test(detail)
        ? said("python.err.index", "python.err.index.hint")
        : null;
    case "ModuleNotFoundError":
      return name
        ? said("python.err.module", "python.err.module.hint", { name: name.split(".")[0] })
        : null;
    case "AttributeError": {
      const found =
        /^module '(.+?)' has no attribute '(.+?)'/.exec(detail) ??
        /^'(.+?)' object has no attribute '(.+?)'/.exec(detail);
      return found
        ? said("python.err.attribute", "python.err.attribute.hint", {
            owner: found[1],
            name: found[2],
          })
        : null;
    }
    case "TurtleGraphicsError": {
      const color = /^bad color string: (.*)$/.exec(detail);
      if (color) return said("python.err.color", "python.err.color.hint", { value: color[1] });
      return /tastatur, mus/.test(detail)
        ? said("python.err.turtleEvents", "python.err.turtleEvents.hint")
        : null;
    }
    case "RecursionError":
      return said("python.err.recursion", "python.err.recursion.hint");
    case "RuntimeError":
      return /^input\(\) is not available/.test(detail)
        ? said("python.err.noInput", "python.err.noInput.hint")
        : null;
    default:
      return null;
  }
}

/** Forklaringen på feilen, eller null når den ikke er kjent. */
export function explain(error: PyError): Explanation | null {
  const found = match(error);
  if (!found) return null;
  const suggestion =
    found.title === "python.err.word"
      ? null
      : (/Did you mean: '(.+?)'\?/.exec(error.message)?.[1] ?? null);
  return { ...found, suggestion };
}
