import { t } from "../../i18n";

export default function DecimalSuggestion(props: {
  source: string;
  onAccept: (source: string) => void;
}) {
  return (
    <div class="hint decimal-suggestion">
      {t("input.commaSeparates")}{" "}
      <button
        type="button"
        class="tekstknapp kant chip"
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => props.onAccept(props.source)}
      >
        {t("input.correctDecimal", { number: props.source })}
      </button>
    </div>
  );
}
