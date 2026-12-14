Kode: ui/src/components/python/PythonRunStrip.tsx, ui/src/design/components.css

# Statuschip

Liten status ved siden av en handling, for eksempel kjørestatus i Python.

- Hver status har både ikon og ord, aldri bare farge: Klar, Kjører …, Venter på svar, Ferdig på *n* s, Stoppet på linje *n*.
- Ren status, ikke en knapp: ingen kant, fyll eller pille. Bare ikon og ord, så den ikke ser klikkbar ut ved siden av en handling.
- `.ok` og `.kjorer` (`matte`-ikon), `.feil` (`penn`-ikon) og nøytral.
- Står i en `aria-live="polite"`-region, så endringer leses opp.
