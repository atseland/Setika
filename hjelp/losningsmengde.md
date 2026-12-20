---
id: losningsmengde
type: begrep
title: Løsningsmengde, ∨ og {}
summary: Hvordan du leser svarene fra Løs: ∨, tomme mengder, klammer og generelle løsninger.
commands: Løs, KLøs
---

Løs gir alle løsningene den finner. Tegnene i svaret betyr dette:

| I svaret | Betyr |
|---|---|
| ∨ | «eller»: hver løsning for seg |
| `{}` | den tomme mengden: ingen reelle løsninger |
| `{x > 2}` | mengden av alle x som oppfyller ulikheten |
| `k ∈ ℤ` | k er et helt tall: uendelig mange løsninger |

```cas
Løs(x^2 - 5x + 6 = 0)
→ x = 2 ∨ x = 3
```

## Ingen reelle løsninger

Merknaden viser de komplekse løsningene. KLøs gir dem som svar:

```cas
Løs(x^2 = -1)
= {}
Merknad: Ingen reelle løsninger. Komplekse løsninger (KLøs): x = -i ∨ x = i
KLøs(x^2 = -1)
→ x = -i ∨ x = i
```

## Uendelig mange løsninger

En trigonometrisk likning har en generell løsning der k er et helt tall:

```cas
Løs(sin(x) = 1/2)
→ x = π/6 + k·2π ∨ x = 5*π/6 + k·2π (k ∈ ℤ)
```

Hvis du bare vil ha løsningene i et intervall, skriver du intervallet etter et komma:

```cas
Løs(sin(x) = 1/2, 0 <= x <= 2π)
→ x = π/6 ∨ x = 5*π/6
```

Svar på ulikheter står i [Løs en ulikhet](ulikhet.md).
