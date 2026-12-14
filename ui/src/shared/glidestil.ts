/** Hvor stor del av sporet (0–100 %) som er fylt, til `--fyll` på `input[type="range"]`. */
export function glideFyll(min: number, max: number, value: number): string {
  const spenn = max - min;
  const andel = spenn > 0 ? (value - min) / spenn : 0;
  return `--fyll: ${Math.min(100, Math.max(0, andel * 100)).toFixed(2)}%`;
}
