// Avkrysning (docs/design/system/components/Avkrysning): en ja/nei-rad og en radiogruppe med
// `.avkryss`, brukt i dialoger der valget gjelder når brukeren trykker Bruk eller Lagre.
import { createUniqueId, For } from "solid-js";
import { ariaBool } from "../../shared/aria";

export function Check(props: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <label class="avkryss check-row">
      <input
        type="checkbox"
        checked={props.checked}
        aria-disabled={ariaBool(props.disabled)}
        onClick={(e) => props.disabled && e.preventDefault()}
        onChange={(e) => props.onChange(e.currentTarget.checked)}
      />
      <span>{props.label}</span>
    </label>
  );
}

/** Valg av ett alternativ i en liten gruppe, med radioknapper (lange tekster passer ikke i et segment). */
export function RadioGroup<T extends string>(props: {
  legend: string;
  values: T[];
  value: T;
  label: (value: T) => string;
  onChange: (value: T) => void;
}) {
  const name = createUniqueId();
  return (
    <fieldset class="inn-gruppe">
      <legend>{props.legend}</legend>
      <For each={props.values}>
        {(value) => (
          <label class="avkryss">
            <input
              type="radio"
              name={name}
              checked={props.value === value}
              onChange={() => props.onChange(value)}
            />
            {props.label(value)}
          </label>
        )}
      </For>
    </fieldset>
  );
}
