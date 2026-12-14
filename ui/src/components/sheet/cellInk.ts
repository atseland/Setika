export function cellInk(rgb: number | null | undefined) {
  if (rgb == null) return undefined;
  const luminance = (rgb >> 16) * 0.299 + ((rgb >> 8) & 255) * 0.587 + (rgb & 255) * 0.114;
  return luminance < 137 ? "white" : "black";
}
