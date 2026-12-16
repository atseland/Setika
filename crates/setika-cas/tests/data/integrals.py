# /// script
# dependencies = ["sympy==1.14.0"]
# ///
"""Regenerer den uavhengige fasiten med uv run integrals.py."""
from pathlib import Path
import sympy as sp

x = sp.Symbol("x", real=True)
rows = []
for integrand, lo, hi in [
    (x**2, 0, 2), (x**3 - 2*x, -1, 2), (x**4 + 2*x**2, -2, 2),
    (sp.sqrt(x), 0, 4), (sp.sqrt((x+1)**2), -3, 0),
    (sp.sqrt((x+1)**2), 0, 1), (sp.sin(x), 0, sp.pi),
    (sp.cos(x)**2, 0, sp.pi), (sp.exp(x), 0, 1),
]:
    question = f"Integral({integrand}; x, {lo}, {hi})"
    result = sp.integrate(integrand, (x, lo, hi))
    rows.append(f"{question}\t{result}".replace("**","^").replace("Abs(", "abs(").replace("pi","π").replace("E","e"))
Path(__file__).with_suffix(".tsv").write_text("\n".join(rows)+"\n")
