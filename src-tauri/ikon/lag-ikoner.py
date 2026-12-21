"""Lager Setika-ikonet for hvert OS og faviconet fra én tegning (N6, ny drakt D359).

Kjør fra repoet:  python3 -I src-tauri/ikon/lag-ikoner.py
Skriver SVG-kildene i src-tauri/ikon/ (web.svg kopieres for hånd til landingssiden,
lektorseland_no/portal/setika/public/setika-logo.svg), ikonpakken i src-tauri/icons/ og faviconet i ui/public/.
Krever cargo tauri (rasteriserer SVG med resvg) og iconutil (macOS).

Formene følger plattformens retningslinjer (D359 i docs/beslutninger.md):
- macOS: avrundet firkant på 824 av 1024 px med skygge (Apples mal).
- Windows: plate som fyller 48-rutenettet med 2 px hjørner ved 48 px (Microsofts app-icon-construction).
- Linux: GNOME-stil, flat flate på 96 av 128 px med mørkere front nederst og ingen skygge utenfor.
- Små størrelser (16-32 px) og favicon: flat variant med tykkere kurve og større kule.
"""

import math
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ROT = Path(__file__).resolve().parents[2]
IKON = ROT / "src-tauri" / "ikon"
ICONS = ROT / "src-tauri" / "icons"
PUBLIC = ROT / "ui" / "public"

PETROL = ("#3c9f99", "#16676d", "#10384a")  # fargeovergang lys, midt, mørk
PETROL_FLAT = "#13706a"
KURVE = "#e8fbf5"
AREAL = "#8ff0dc"

# Merket i koordinater relativt til flaten (0-1). «full» for store størrelser, «liten» for 16-32 px.
MERKE = {
    "full": dict(x0=0.1165, x1=0.883, base=0.709, a=0.364, sigma=0.136, strek=0.0607, kule=0.0898, loft=0.036, bunn=0.757),
    "liten": dict(x0=0.10, x1=0.90, base=0.73, a=0.40, sigma=0.15, strek=0.105, kule=0.135, loft=0.035, bunn=0.76),
}


def kurve(px, py, w, m):
    """Normalfordelingskurven som SVG-sti, og toppunktets y."""
    pts = []
    for i in range(121):
        t = m["x0"] + (m["x1"] - m["x0"]) * i / 120
        y = m["base"] - m["a"] * math.exp(-(((t - 0.5) / m["sigma"]) ** 2) / 2)
        pts.append((px + t * w, py + y * w))
    sti = "M" + " L".join(f"{x:.1f} {y:.1f}" for x, y in pts)
    return sti, py + (m["base"] - m["a"]) * w


def merke(px, py, w, m, flat):
    sti, topp = kurve(px, py, w, MERKE[m])
    mm = MERKE[m]
    bunn = py + mm["bunn"] * w
    x0, x1 = px + mm["x0"] * w, px + mm["x1"] * w
    areal = f"{sti} L{x1:.1f} {bunn:.1f} L{x0:.1f} {bunn:.1f}Z"
    fyll = f'fill="{AREAL}" fill-opacity=".38"' if flat else 'fill="url(#areal)"'
    kule = 'fill="#f59e0b"' if flat else 'fill="url(#kule)" filter="url(#kuleskygge)"'
    return (
        f'  <path d="{areal}" {fyll}/>\n'
        f'  <path d="{sti}" fill="none" stroke="{KURVE}" stroke-width="{mm["strek"] * w:.1f}" '
        f'stroke-linecap="round" stroke-linejoin="round"/>\n'
        f'  <circle cx="{px + w / 2:.1f}" cy="{topp - mm["loft"] * w:.1f}" r="{mm["kule"] * w:.1f}" {kule}/>\n'
    ), topp, bunn


def defs(topp, bunn, plate_x, plate_w):
    return f"""  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{PETROL[0]}"/>
      <stop offset=".5" stop-color="{PETROL[1]}"/>
      <stop offset="1" stop-color="{PETROL[2]}"/>
    </linearGradient>
    <radialGradient id="glans" cx="{plate_x + plate_w * 0.16:.0f}" cy="{plate_x + plate_w * 0.11:.0f}" r="{plate_w * 0.63:.0f}" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#ffffff" stop-opacity=".22"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="areal" x1="0" y1="{topp:.0f}" x2="0" y2="{bunn:.0f}" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="{AREAL}" stop-opacity=".5"/>
      <stop offset="1" stop-color="{AREAL}" stop-opacity="0"/>
    </linearGradient>
    <radialGradient id="kule" cx=".38" cy=".32" r=".75">
      <stop offset="0" stop-color="#ffd98a"/>
      <stop offset=".55" stop-color="#f5a524"/>
      <stop offset="1" stop-color="#d97706"/>
    </radialGradient>
    <filter id="kuleskygge" x="-50%" y="-50%" width="200%" height="200%">
      <feDropShadow dx="0" dy="{plate_w * 0.012:.1f}" stdDeviation="{plate_w * 0.015:.1f}" flood-color="#04262c" flood-opacity=".45"/>
    </filter>
    <filter id="skygge" x="-20%" y="-20%" width="140%" height="140%">
      <feDropShadow dx="0" dy="12" stdDeviation="14" flood-color="#000000" flood-opacity=".3"/>
    </filter>
  </defs>
"""


def svg(navn, kommentar, kropp):
    tekst = (
        '<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">\n'
        f"  <!-- {kommentar} Laget av lag-ikoner.py; rediger skriptet, ikke filen. -->\n{kropp}</svg>\n"
    )
    (IKON / f"{navn}.svg").write_text(tekst)
    return IKON / f"{navn}.svg"


def plate_med_merke(navn, kommentar, x, y, w, rx, m, flat, skygge=False):
    tegn, topp, bunn = merke(x, y, w, m, flat)
    kropp = "" if flat else defs(topp, bunn, x, w)
    fyll = f'fill="{PETROL_FLAT}"' if flat else 'fill="url(#bg)"'
    s = ' filter="url(#skygge)"' if skygge else ""
    kropp += f'  <rect x="{x}" y="{y}" width="{w}" height="{w}" rx="{rx}" {fyll}{s}/>\n'
    if not flat:
        kropp += f'  <rect x="{x}" y="{y}" width="{w}" height="{w}" rx="{rx}" fill="url(#glans)"/>\n'
    return svg(navn, kommentar, kropp + tegn)


def linux():
    # GNOME: 128-rutenett, flaten 96 px bred, topp 12-108 og front 108-112 (4 px), alt ganger 8.
    x, y, w, rx, front = 128, 96, 768, 96, 32
    tegn, _, _ = merke(x, y, w, "full", flat=True)
    kropp = (
        f'  <rect x="{x}" y="{y + front}" width="{w}" height="{w}" rx="{rx}" fill="#0b4a50"/>\n'
        f'  <rect x="{x}" y="{y}" width="{w}" height="{w}" rx="{rx}" fill="{PETROL_FLAT}"/>\n'
    )
    # Kulen er en buet flate og får fargeovergang (GNOME: overganger bare på buede flater).
    tegn = tegn.replace('fill="#f59e0b"', 'fill="url(#kule)"')
    defs_kule = """  <defs>
    <radialGradient id="kule" cx=".38" cy=".32" r=".75">
      <stop offset="0" stop-color="#ffd98a"/>
      <stop offset=".55" stop-color="#f5a524"/>
      <stop offset="1" stop-color="#d97706"/>
    </radialGradient>
  </defs>
"""
    return svg("linux", "Linux (GNOME-stil): flat flate med mørkere front, ingen skygge utenfor.", defs_kule + kropp + tegn)


def tauri(kilde, ut, storrelser=None):
    cmd = ["cargo", "tauri", "icon", str(kilde), "-o", str(ut)]
    if storrelser:
        cmd += ["-p", ",".join(str(s) for s in storrelser)]
    r = subprocess.run(cmd, cwd=ROT, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{' '.join(cmd)} feilet:\n{r.stdout}{r.stderr}")


def png(kilde, storrelse, tmp):
    ut = Path(tmp) / f"{kilde.stem}-{storrelse}"
    if not (ut / f"{storrelse}x{storrelse}.png").exists():
        tauri(kilde, ut, [storrelse])
    return ut / f"{storrelse}x{storrelse}.png"


def ico(fil, bilder):
    """ICO med PNG-bilder: [(størrelse, sti)]."""
    data = [p.read_bytes() for _, p in bilder]
    hode = struct.pack("<HHH", 0, 1, len(bilder))
    off = 6 + 16 * len(bilder)
    kat = b""
    for (s, _), d in zip(bilder, data):
        kat += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(d), off)
        off += len(d)
    fil.write_bytes(hode + kat + b"".join(data))


def main():
    IKON.mkdir(exist_ok=True)
    macos = plate_med_merke("macos", "macOS: avrundet firkant etter Apples mal (824 px flate på 1024 px).", 100, 100, 824, 185, "full", False, skygge=True)
    macos_liten = plate_med_merke("macos-liten", "macOS 16-32 px: flat, tykkere kurve.", 100, 100, 824, 185, "liten", True)
    windows = plate_med_merke("windows", "Windows: plate i 48-rutenettet med 2 px hjørner ved 48 px.", 43, 43, 938, 43, "full", False)
    windows_liten = plate_med_merke("windows-liten", "Windows 16-32 px: flat, fyller lerretet, samme hjørner som windows.svg.", 0, 0, 1024, 47, "liten", True)
    favicon = plate_med_merke("favicon", "Favicon: flat, avrundet firkant.", 0, 0, 1024, 184, "liten", True)
    plate_med_merke("web", "Web: logoen på landingssiden (fra ca. 40 px), avrundet firkant som faviconet.", 0, 0, 1024, 184, "full", False)
    ios = plate_med_merke("ios", "apple-touch-icon: hel flate, systemet runder hjørnene.", 0, 0, 1024, 0, "full", False)
    lin = linux()

    with tempfile.TemporaryDirectory() as tmp:
        # Windows-flisene (MSIX) fra Windows-tegningen; resten av standardsettet skrives over under.
        tauri(windows, Path(tmp) / "win")
        for f in (Path(tmp) / "win").glob("*Logo.png"):
            shutil.copy(f, ICONS / f.name)
        ico(ICONS / "icon.ico", [(s, png(windows_liten, s, tmp)) for s in (16, 24, 32)] + [(s, png(windows, s, tmp)) for s in (48, 64, 256)])

        # Linux bruker PNG-ene i tauri.conf.json.
        for navn, s in (("32x32", 32), ("64x64", 64), ("128x128", 128), ("128x128@2x", 256), ("icon", 512)):
            shutil.copy(png(lin, s, tmp), ICONS / f"{navn}.png")

        sett = Path(tmp) / "Setika.iconset"
        sett.mkdir()
        for pt in (16, 32, 128, 256, 512):
            for skala in (1, 2):
                px = pt * skala
                kilde = macos_liten if px <= 32 else macos
                suffiks = "" if skala == 1 else "@2x"
                shutil.copy(png(kilde, px, tmp), sett / f"icon_{pt}x{pt}{suffiks}.png")
        subprocess.run(["iconutil", "-c", "icns", str(sett), "-o", str(ICONS / "icon.icns")], check=True)

        shutil.copy(favicon, PUBLIC / "favicon.svg")
        ico(PUBLIC / "favicon.ico", [(s, png(favicon, s, tmp)) for s in (16, 32, 48)])
        shutil.copy(png(ios, 180, tmp), PUBLIC / "apple-touch-icon.png")
    print("Ikoner skrevet til", ICONS.relative_to(ROT), "og", PUBLIC.relative_to(ROT))


if __name__ == "__main__":
    sys.exit(main())
