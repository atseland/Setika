// Tekstene og punktmerkene ligger som vanlige elementer over lerretet.
import { applySettings, docSettings } from "../state/prefs";
import { fail } from "../state";
import type { Vec3 } from "../backend/spaceApi";
import { viewBox } from "./camera";
import { MARKS, markOf, type Mark } from "./marks";
import { orbit } from "./orbit";
import { placeTicks } from "./ticks";
import type { LabelItem, PointItem, SpaceRenderer } from "./renderer";

interface Placed {
  element: HTMLElement;
  pos: Vec3;
  /** Tall på en akse: plasseres av `placeTicks`, midtstilt. */
  tick?: string;
}

export function spaceOverlay(host: () => HTMLElement, color: (name: string) => string) {
  let marks: Placed[] = [];
  return {
    build(labels: LabelItem[], points: PointItem[]) {
      const element = (
        kind: "label" | "point",
        mark: Mark,
        pos: Vec3,
        text: string,
        tint: string,
      ) => {
        const node = document.createElement("span");
        node.setAttribute("aria-hidden", "true");
        node.className = `space-${kind} ${mark.className}`;
        node.textContent = text;
        // Størrelse, skrift og lapp kommer fra designets klasser; her settes bare farge og plass.
        Object.assign(node.style, {
          color: kind === "point" ? "" : color(tint),
          margin: mark === MARKS.tick ? "0" : `${mark.dy}px 0 0 ${mark.dx}px`,
        });
        return { element: node, pos, ...(mark === MARKS.tick ? { tick: text } : {}) };
      };
      marks = labels.map((l) =>
        element("label", markOf(l.style.color), l.pos, l.text, l.style.color),
      );
      let axis = 0;
      labels.forEach((label, i) => {
        const mark = marks[i];
        if (label.style.color !== "--axis" || axis >= 3) return;
        const index = axis++;
        const input = document.createElement("input");
        input.className = mark.element.className + " space-axis";
        input.style.cssText = mark.element.style.cssText;
        input.value = label.text;
        input.maxLength = 40;
        input.setAttribute("aria-label", ["x", "y", "z"][index] ?? label.text);
        input.onfocus = () => input.select();
        input.onkeydown = (event) => {
          event.stopPropagation();
          if (event.key === "Escape") input.value = label.text;
          if (event.key === "Enter" || event.key === "Escape") input.blur();
        };
        input.onblur = () => {
          const value = input.value.trim();
          if (value === label.text) return;
          const settings = docSettings();
          const spaceAxes: typeof settings.spaceAxes = [...settings.spaceAxes];
          spaceAxes[index] = value;
          void applySettings({ ...settings, spaceAxes }).catch(fail);
        };
        mark.element = input;
      });
      for (const p of points) {
        const mark = element("point", MARKS.point, p.pos, p.label ?? "", p.style.color);
        if (p.object !== null) mark.element.dataset.object = String(p.object);
        if (p.draggable) mark.element.dataset.draggable = "";
        marks.push(mark);
      }
      host().replaceChildren(...marks.map((m) => m.element));
    },

    /** Legg merkene der kameraet viser punktene. */
    place(view: SpaceRenderer) {
      const ticks = marks.filter((m) => m.tick !== undefined);
      const { min, max } = viewBox(orbit());
      const origin = [0, 1, 2].map((a) => Math.min(max[a], Math.max(min[a], 0))) as Vec3;
      const spots = placeTicks(
        ticks.map((m) => ({ text: m.tick ?? "", pos: m.pos })),
        origin,
        (at) => view.project(at),
      );
      ticks.forEach((m, i) => {
        const spot = spots[i];
        m.element.hidden = !spot;
        if (spot)
          m.element.style.transform = `translate(${spot.x}px, ${spot.y}px) translate(-50%, -50%)`;
      });
      for (const { element, pos, tick } of marks) {
        if (tick !== undefined) continue;
        const at = view.project(pos);
        element.hidden = !at.visible;
        element.style.transform = `translate(${at.x}px, ${at.y}px)`;
      }
    },
  };
}
