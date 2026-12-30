// Merket til objektet i grafikken, i venstre kant av CAS-raden, så raden kan kobles til figuren:
// en loddrett strek i objektets farge med samme strektype som i grafen, eller punktmerket på linje
// med svaret. Merket kommer fra `patternOf` (shared/a11y.ts), samme som tegningen bruker.
import { Show } from "solid-js";
import { type PatternMark } from "../../shared/a11y";
import { cssColor } from "../../shared/color";

export default function PatternBadge(props: { mark: PatternMark; color?: string }) {
  const color = () => (props.color ? cssColor(props.color) : "currentColor");
  const dash = () => props.mark.dash?.join(" ");
  return (
    <Show
      when={props.mark.stroke}
      fallback={
        <svg
          class="pattern-badge punkt"
          viewBox="0 0 24 24"
          aria-hidden="true"
          data-pattern-dash={dash() ?? "solid"}
          data-pattern-shape={props.mark.shape}
          style={{ color: color() }}
        >
          <Shape shape={props.mark.shape} />
        </svg>
      }
    >
      {/* Uten `viewBox`: streken er så høy som raden, og stiplingen har samme mål som i grafen. */}
      <svg
        class="pattern-badge strek"
        aria-hidden="true"
        data-pattern-dash={dash() ?? "solid"}
        data-pattern-shape={props.mark.shape}
        style={{ color: color() }}
      >
        <line x1="50%" y1="0" x2="50%" y2="100%" stroke-dasharray={dash()} />
      </svg>
    </Show>
  );
}

function Shape(props: { shape: PatternMark["shape"] }) {
  return (
    <>
      {props.shape === "dot" && <circle cx="12" cy="12" r="6" fill="currentColor" />}
      {props.shape === "square" && <rect x="6" y="6" width="12" height="12" fill="currentColor" />}
      {props.shape === "diamond" && <path d="M12 4 20 12 12 20 4 12Z" fill="currentColor" />}
      {props.shape === "ring" && (
        <circle cx="12" cy="12" r="6" fill="none" stroke="currentColor" stroke-width="2.5" />
      )}
      {props.shape === "cross" && (
        <path d="M5 5 19 19M19 5 5 19" stroke="currentColor" stroke-width="2.5" />
      )}
    </>
  );
}
