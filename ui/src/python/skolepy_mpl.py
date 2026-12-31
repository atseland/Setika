# matplotlib-backend som sender figurene til grensesnittet som PNG i stedet for å åpne et vindu.
# Hver figur får også en språknøytral beskrivelse (type, titler, akser), som grensesnittet gjør om
# til alt-tekst på elevens språk.
import io
import json
import math
import os
import re
import sys

from matplotlib._pylab_helpers import Gcf
from matplotlib.backend_bases import FigureManagerBase as FigureManager  # noqa: F401
from matplotlib.axes import Axes
from matplotlib.backends.backend_agg import FigureCanvasAgg as FigureCanvas  # noqa: F401
from matplotlib.cbook import is_math_text
from matplotlib.collections import PathCollection
from matplotlib.colors import to_rgba
from matplotlib.container import BarContainer, ErrorbarContainer, StemContainer
from matplotlib.legend import Legend
from matplotlib.lines import Line2D, _mark_every_path
from matplotlib.markers import MarkerStyle
from matplotlib.patches import Rectangle, Wedge
from matplotlib.path import Path
from matplotlib.text import Annotation, Text

import js
import numpy as np
from pyodide.ffi import to_js

# Tegnes med dobbel oppløsning og vises i halv størrelse, så plottet er skarpt på skjermer med høy
# pikseltetthet.
SCALE = 2


def _label(artist):
    label = artist.get_label()
    return label if label and not label.startswith("_") else None


def _line_label(ax, line):
    """Navnet eleven ga linjen. `errorbar` og `stem` legger `label=` på gruppen, ikke på linjen i den."""
    for c in ax.containers:
        if (isinstance(c, ErrorbarContainer) and c[0] is line) or (isinstance(c, StemContainer) and c.markerline is line):
            return _label(c)
    return _label(line)


_bxp = Axes.bxp


def _box_plots(self, *args, **kwargs):
    """`Axes.bxp` som merker delene av boksplottet: boksen, strekene og uteliggerne er ett boksplott, ikke
    kurver og punkter eleven har tegnet hver for seg."""
    parts = _bxp(self, *args, **kwargs)
    for artist in (a for group in parts.values() for a in group):
        artist._skolepy_box = True
    for median in parts["medians"]:
        median._skolepy_median = True
    return parts


Axes.bxp = _box_plots


def _in_box(artist):
    return getattr(artist, "_skolepy_box", False)


def _number(value):
    value = float(value)
    return float(f"{value:.3g}")


_NOTHING = (None, "None", "none", " ", "")


def _lines(ax):
    """Linjene i aksen med hva eleven ser: «line» har strek, «points» har bare merker (`'o'`,
    `linestyle=''`, `errorbar(fmt='o')`, `stem`), og «guide» er en hjelpelinje. Skjulte linjer, linjer
    uten data, uten både strek og merker, endene på feilstreker og delene av et boksplott er ikke med."""
    caps = {id(cap) for c in ax.containers if isinstance(c, ErrorbarContainer) for cap in c[1]}
    baselines = {id(c.baseline) for c in ax.containers if isinstance(c, StemContainer)}
    found = []
    for line in ax.get_lines():
        if not line.get_visible() or len(line.get_xdata()) == 0 or id(line) in caps or _in_box(line):
            continue
        # axhline og axvline går på tvers av hele aksen og følger ikke dataene.
        if line.get_transform() != ax.transData or id(line) in baselines:
            found.append(("guide", line))
        elif line.get_linestyle() not in _NOTHING and line.get_linewidth() > 0:
            found.append(("line", line))
        elif line.get_marker() not in _NOTHING and line.get_markersize() > 0:
            found.append(("points", line))
    return found


def _scatters(ax):
    """Punktsettene fra `scatter` som vises og har punkter."""
    return [c for c in ax.collections
            if isinstance(c, PathCollection) and c.get_visible() and len(c.get_offsets()) > 0]


def _marked(ax, line):
    """Punktene matplotlib tegner merker på: alle, eller dem `markevery` velger."""
    path = Path(line.get_xydata())
    every = line.get_markevery()
    return path.vertices if every is None else _mark_every_path(every, path, ax.transData, ax).vertices


def _line_points(ax, kind, line):
    """Punktene i en linje slik eleven ser dem: `markevery` skjuler punkter når linjen ikke har strek."""
    points = _points(line.get_xdata(), line.get_ydata(), kind == "line")
    if kind == "points" and line.get_markevery() is not None:
        return _points(*zip(*_marked(ax, line)), False)
    return points


def _axes(ax):
    lines = _lines(ax)
    curves = [line for kind, line in lines if kind == "line"]
    dots = [line for kind, line in lines if kind == "points"]
    scatters = _scatters(ax)
    bars = [c for c in ax.containers if isinstance(c, BarContainer)]
    in_bars = {id(patch) for container in bars for patch in container}
    loose = [p for p in ax.patches if isinstance(p, Rectangle) and id(p) not in in_bars]
    # `axvspan` og `axhspan` går på tvers av hele aksen: et markert område, ikke en søyle.
    spans = [p for p in loose if p.get_data_transform() != ax.transData]
    wedges = [p for p in ax.patches if isinstance(p, Wedge)]
    x0, x1 = ax.get_xlim()
    y0, y1 = ax.get_ylim()
    return {
        "title": ax.get_title() or None,
        "xlabel": ax.get_xlabel() or None,
        "ylabel": ax.get_ylabel() or None,
        "xlim": [_number(x0), _number(x1)],
        "ylim": [_number(y0), _number(y1)],
        # Akseskalaen («linear», «log» …), eller navnet på koordinatsystemet (f.eks. «polar»).
        "xscale": ax.get_xscale() if ax.name == "rectilinear" else ax.name,
        "yscale": ax.get_yscale() if ax.name == "rectilinear" else ax.name,
        "curves": len(curves),
        "guides": sum(kind == "guide" for kind, _ in lines),
        "points": sum(len(c.get_offsets()) for c in scatters) + sum(int(np.isfinite(_marked(ax, d)).all(axis=1).sum()) for d in dots),
        "bars": sum(len(c) for c in bars) + len(loose) - len(spans),
        "boxes": sum(getattr(line, "_skolepy_median", False) for line in ax.get_lines()),
        "spans": len(spans),
        "wedges": len(wedges),
        "labels": [label for label in [*(_line_label(ax, line) for line in curves + dots),
                                       *map(_label, scatters + bars)] if label][:6],
        "legend": ax.get_legend() is not None,
    }


def describe(figure):
    title = figure._suptitle.get_text() if figure._suptitle else None
    axes = [ax for ax in figure.get_axes() if ax.get_visible() and (ax.axison or ax.patches)]
    return json.dumps({"title": title or None, "axes": [_axes(ax) for ax in axes]})


def _points(xs, ys, keep_breaks):
    """Punktene som [x, y]-par. NaN og uendelige hoppes over, eller blir `None` (et brudd i linjen)
    når `keep_breaks`; bruddet står aldri først, sist eller dobbelt."""
    points = []
    for x, y in zip(xs, ys):
        x, y = float(x), float(y)
        if math.isfinite(x) and math.isfinite(y):
            points.append([x, y])
        elif keep_breaks and points and points[-1] is not None:
            points.append(None)
    if points and points[-1] is None:
        points.pop()
    return points


def _series(axes):
    """Linjene og punktsettene i figuren, til «Send til grafikk»."""
    found = []
    for ax in axes:
        for kind, line in _lines(ax):
            if kind == "guide":
                continue
            try:
                points = _line_points(ax, kind, line)
            except (TypeError, ValueError):
                continue  # Tekstakser, datoer og lignende kan ikke til grafikken.
            if points:
                found.append({"name": _line_label(ax, line) or "", "kind": kind, "points": points})
        for c in _scatters(ax):
            points = _points(*zip(*c.get_offsets()), False)
            if points:
                found.append({"name": _label(c) or "", "kind": "points", "points": points})
    return found


def data(figure):
    """Dataene til «Send til grafikk» som JSON, eller «null» når figuren ikke har noen serier."""
    axes = [ax for ax in figure.get_axes() if ax.get_visible()]
    series = _series(axes)
    if not series:
        return "null"
    x0, x1 = axes[0].get_xlim()
    y0, y1 = axes[0].get_ylim()
    view = {"xmin": min(x0, x1), "xmax": max(x0, x1), "ymin": min(y0, y1), "ymax": max(y0, y1)}
    if not all(math.isfinite(v) for v in view.values()):
        view = None
    return json.dumps({"series": series, "view": view})


def _view(ax):
    x0, x1 = ax.get_xlim()
    y0, y1 = ax.get_ylim()
    return [float(x0), float(x1)], [float(y0), float(y1)]


def _plain(text):
    """Skrives teksten som den står? Matteskrift (`$…$`) og `\\$` tolkes av matplotlib."""
    return not is_math_text(text) and "\\$" not in text


def _plain_tick(text):
    """Aksetall kan også ha matteskriften matplotlib selv bruker til potenser: `pieces` i readableFigure.ts."""
    known = re.sub(r"\\mathdefault|\\times|\\,|\^\{[^{}^_\\]*\}", "", text)
    return _plain(text) or not re.search(r"[\\^_]", known)


def _as_written(text, rotation=0):
    """Kan «Lettlest» skrive teksten slik den står i figuren? Den har verken matteskrift eller dreid tekst."""
    return not text.get_text() or (_plain(text.get_text()) and text.get_rotation() == rotation)


def _ticks(axis, lo, hi, minor):
    """Tallene på en akse slik matplotlib satte dem: [verdi, tekst]. Tekstene finnes først etter en tegning."""
    ticks = axis.get_minor_ticks() if minor else axis.get_major_ticks()
    locs = axis.get_minorticklocs() if minor else axis.get_majorticklocs()
    found = []
    for tick, loc in zip(ticks, locs):
        loc = float(loc)
        if not math.isfinite(loc) or not min(lo, hi) <= loc <= max(lo, hi):
            continue
        label = tick.label1 if tick.label1.get_visible() else tick.label2
        text = label.get_text() if label.get_visible() else ""
        if text and (label.get_rotation() != 0 or not _plain_tick(text)):
            raise ValueError("aksetallene kan ikke skrives slik de står")
        found.append([loc, text])
    return found


def _grid(axis):
    return any(tick.gridline.get_visible() for tick in axis.get_major_ticks())


def _legend(legend, renderer, height):
    box = legend.get_window_extent(renderer)
    return {
        "box": [float(box.x0), float(height - box.y1), float(box.x1), float(height - box.y0)],
        "labels": [t.get_text() for t in legend.get_texts()],
    }


def _scatter_style(collection):
    """Gjennomsiktigheten matplotlib satte, og om alle punktene ser like ut. Med fargekart eller ulike
    farger og størrelser per punkt mister «Lettlest» data ved å bruke én farge; da vises originalen."""
    colors = {tuple(round(float(v), 4) for v in row) for row in collection.get_facecolors()}
    sizes = {round(float(v), 4) for v in collection.get_sizes()}
    alpha = collection.get_alpha()
    if alpha is None:
        alpha = next(iter(colors))[3] if len(colors) == 1 else 1.0
    # Kanten i samme farge som fyllet (edgecolors="face") gjør punktet linjebredden større; «none» gir ingen kant.
    widths = collection.get_linewidths()
    edge = float(widths[0]) if len(widths) and len(collection.get_edgecolors()) else 0.0
    # Uten fyll (facecolors="none") er punktene åpne ringer, som ikke skal bli fylte.
    return {"alpha": float(alpha), "edge": edge, "uniform": collection.get_array() is None and len(colors) == 1 and len(sizes) <= 1}


def _dots(line, points):
    """En linje uten strek som punktsett: samme form og størrelse på merkene som i matplotlib."""
    style = MarkerStyle(line.get_marker(), line.get_fillstyle())
    face = to_rgba(line.get_markerfacecolor(), line.get_alpha())
    size = float(line.get_markersize())
    return {
        "name": _label(line),
        "points": [[x, y, size**2] for x, y in points],
        "marker": _marker(style.get_path().transformed(style.get_transform())),
        "alpha": float(face[3]),
        "edge": float(line.get_markeredgewidth()),
        # Åpne ringer og merker med egen kantfarge mister betydningen med én farge; da vises originalen.
        "uniform": face == to_rgba(line.get_markeredgecolor(), line.get_alpha()),
    }


def _marker(path):
    """Formen på et merke, normalisert (diameter 1) som banen matplotlib bruker."""
    return {
        "vertices": [[round(float(x), 4), round(float(y), 4)] for x, y in path.vertices],
        "codes": [int(c) for c in path.codes] if path.codes is not None else None,
    }


def _redrawable(ax, artist):
    """Er dette noe «Lettlest» kan tegne slik det står i figuren?"""
    if isinstance(artist, Text) and not artist.get_text():
        # `annotate("", …)` med `arrowprops` er en pil.
        return getattr(artist, "arrow_patch", None) is None
    if not artist.get_visible():
        return False
    if _in_box(artist):
        return False
    if isinstance(artist, Line2D):
        if artist.get_transform() != ax.transData or artist.get_drawstyle() != "default":
            return False
        # Enkeltpiksler, og merker på bare noen av punktene, har ingen motpart.
        return ("points", artist) not in _lines(ax) or (artist.get_markevery() is None and artist.get_marker() != ",")
    if isinstance(artist, PathCollection):
        return artist.get_offset_transform() == ax.transData
    if isinstance(artist, Rectangle):
        return artist.get_data_transform() == ax.transData and artist.get_angle() == 0
    if isinstance(artist, Wedge):
        return artist.get_data_transform() == ax.transData
    if isinstance(artist, Text) and not isinstance(artist, Annotation):
        return artist in ax.texts and artist.get_transform() == ax.transData and _as_written(artist)
    return False


def _all_redrawable(figure, axes):
    """Kan «Lettlest» tegne alt i figuren? Ellers vises originalen, så ingenting faller bort (D166)."""
    legends = [*figure.legends, *(ax.get_legend() for ax in axes)]
    if any(legend and (legend.get_title().get_text() or not all(map(_as_written, legend.get_texts()))) for legend in legends):
        return False
    for child in figure.get_children():
        empty = isinstance(child, Text) and not child.get_text()
        if not (child is figure.patch or empty or isinstance(child, (Axes, Legend))):
            return False
    for ax in axes:
        own = [ax.patch, ax.title, ax.xaxis, ax.yaxis, ax.get_legend(), *ax.spines.values()]
        written = (_as_written(ax.title) and _as_written(ax.xaxis.label) and _as_written(ax.yaxis.label, 90)
                   and all(_plain(axis.get_offset_text().get_text()) for axis in (ax.xaxis, ax.yaxis)))
        if not ax.axison or not written or not all(child in own or _redrawable(ax, child) for child in ax.get_children()):
            return False
    return True


def _axes_layout(ax, renderer, width, height):
    xlim, ylim = _view(ax)
    pos = ax.get_position()
    frame = ax.get_frame_on()
    in_bars = set()
    bars = []
    for container in ax.containers:
        if not isinstance(container, BarContainer):
            continue
        rects = []
        for patch in container:
            in_bars.add(id(patch))
            rects.append([float(patch.get_x()), float(patch.get_y()), float(patch.get_width()), float(patch.get_height())])
        bars.append({"name": _label(container), "rects": rects})
    loose = [p for p in ax.patches if isinstance(p, Rectangle) and id(p) not in in_bars]
    if loose:
        bars.append({"name": None, "rects": [[float(p.get_x()), float(p.get_y()), float(p.get_width()), float(p.get_height())] for p in loose]})
    wedges = []
    for patch in ax.patches:
        if isinstance(patch, Wedge):
            wedges.append({
                "center": [float(patch.center[0]), float(patch.center[1])],
                "r": float(patch.r),
                "width": float(patch.width) if patch.width is not None else None,
                "theta1": float(patch.theta1),
                "theta2": float(patch.theta2),
            })
    lines = []
    scatters = []
    for kind, line in _lines(ax):
        try:
            points = _line_points(ax, kind, line)
        except (TypeError, ValueError):
            raise ValueError("tekstakse") from None
        if points and kind == "line":
            lines.append({"name": _line_label(ax, line), "points": points})
        elif points:
            scatters.append(_dots(line, points))
    for c in _scatters(ax):
        points = []
        sizes = c.get_sizes()
        for i, (x, y) in enumerate(c.get_offsets()):
            x, y = float(x), float(y)
            if math.isfinite(x) and math.isfinite(y):
                points.append([x, y, float(sizes[i % len(sizes)]) if len(sizes) else 36.0])
        if points:
            scatters.append({"name": _label(c), "points": points, "marker": _marker(c.get_paths()[0]), **_scatter_style(c)})
    texts = []
    for text in ax.texts:
        if isinstance(text, Annotation) or not text.get_text():
            continue
        x, y = text.get_position()
        texts.append({"x": float(x), "y": float(y), "text": text.get_text(), "ha": text.get_ha(), "va": text.get_va()})
    spines = {name: bool(frame and spine.get_visible()) for name, spine in ax.spines.items()}
    return {
        "box": [pos.x0 * width, (1 - pos.y1) * height, pos.x1 * width, (1 - pos.y0) * height],
        "xlim": xlim,
        "ylim": ylim,
        "xscale": ax.get_xscale(),
        "yscale": ax.get_yscale(),
        "title": ax.get_title() or None,
        "xlabel": ax.get_xlabel() or None,
        "ylabel": ax.get_ylabel() or None,
        "xticks": _ticks(ax.xaxis, *xlim, False),
        "yticks": _ticks(ax.yaxis, *ylim, False),
        "xminor": _ticks(ax.xaxis, *xlim, True),
        "yminor": _ticks(ax.yaxis, *ylim, True),
        "xoffset": ax.xaxis.get_offset_text().get_text(),
        "yoffset": ax.yaxis.get_offset_text().get_text(),
        "xtop": ax.xaxis.get_ticks_position() == "top",
        "yright": ax.yaxis.get_ticks_position() == "right",
        "xgrid": _grid(ax.xaxis),
        "ygrid": _grid(ax.yaxis),
        "spines": spines,
        "lines": lines,
        "scatters": scatters,
        "bars": bars,
        "wedges": wedges,
        "texts": texts,
        "legend": ax.get_legend() and _legend(ax.get_legend(), renderer, height),
    }


def layout(figure):
    """Det grensesnittet trenger for å tegne figuren på nytt som «Lettlest»: aksenes plassering, tall og
    seriene slik matplotlib har dem. «null» for figurer med flere uavhengige akser, for polare akser og når
    noe i figuren ikke kan tegnes på nytt; de vises som originalen. Én akse og to y-akser (twinx) støttes."""
    axes = [ax for ax in figure.get_axes() if ax.get_visible()]
    if not axes or any(ax.name != "rectilinear" for ax in axes):
        return "null"
    first = axes[0]
    # Delplott med `sharex=True` deler også x-akse, men står hver for seg.
    twin = (len(axes) == 2 and first.get_shared_x_axes().joined(first, axes[1])
            and np.allclose(first.get_position().bounds, axes[1].get_position().bounds))
    if (len(axes) != 1 and not twin) or not _all_redrawable(figure, axes):
        return "null"
    figure.canvas.draw()
    renderer = figure.canvas.get_renderer()
    width, height = (float(v) for v in figure.get_size_inches() * figure.dpi)
    return json.dumps({
        "width": width,
        "height": height,
        "twin": twin,
        "dpi": float(figure.dpi),
        "axes": [_axes_layout(ax, renderer, width, height) for ax in axes],
        # Forklaringer som hører til figuren (fig.legend), ikke en akse.
        "legends": [_legend(legend, renderer, height) for legend in figure.legends],
    })


def _caller():
    """Linjen i elevens kode som kalte show(), og fila (tom for main.py); (0, "") hvis ukjent."""
    frame = sys._getframe(1)
    while frame is not None:
        name = frame.f_code.co_filename
        if name == "main.py":
            return frame.f_lineno, ""
        if os.path.dirname(name) == "/home/pyodide/skolepy":
            return frame.f_lineno, os.path.basename(name)
        frame = frame.f_back
    return 0, ""


def show(*args, **kwargs):
    line, file = _caller()
    for manager in Gcf.get_all_fig_managers():
        figure = manager.canvas.figure
        buffer = io.BytesIO()
        figure.savefig(buffer, format="png", dpi=figure.dpi * SCALE)
        width, height = figure.get_size_inches() * figure.dpi
        try:
            description = describe(figure)
        except Exception:
            # Beskrivelsen er et tillegg; figuren skal vises selv om den feiler.
            description = "null"
        try:
            series = data(figure)
        except Exception:
            series = "null"
        try:
            readable = layout(figure)
        except Exception:
            # Uten oppsettet vises figuren som originalen i Lettlest.
            readable = "null"
        js.skolepyFigure(to_js(buffer.getvalue()), float(width), float(height), description, series, readable, line, file)
    Gcf.destroy_all()
