export type ImagePoint = { x: number; y: number };

export type ImageSize = { width: number; height: number };

export type ImageMark =
  | { kind: "rect"; x: number; y: number; width: number; height: number }
  | { kind: "lasso"; points: ImagePoint[] }
  | { kind: "brush"; points: ImagePoint[]; size: number };

const clamp = (n: number, max: number) => Math.min(max, Math.max(0, n));

function rectangle(a: ImagePoint, b: ImagePoint, size: ImageSize) {
  const x = Math.round(clamp(Math.min(a.x, b.x), size.width)),
    y = Math.round(clamp(Math.min(a.y, b.y), size.height));
  return {
    x,
    y,
    width: Math.round(clamp(Math.max(a.x, b.x), size.width)) - x,
    height: Math.round(clamp(Math.max(a.y, b.y), size.height)) - y,
  };
}

export function markBounds(marks: readonly ImageMark[], size: ImageSize) {
  if (!marks.length) return { x: 0, y: 0, width: 0, height: 0 };
  let x = Infinity,
    y = Infinity,
    right = -Infinity,
    bottom = -Infinity;
  const take = (p: ImagePoint, r = 0) => {
    x = Math.min(x, p.x - r);
    y = Math.min(y, p.y - r);
    right = Math.max(right, p.x + r);
    bottom = Math.max(bottom, p.y + r);
  };
  for (const mark of marks)
    if (mark.kind === "rect") {
      take(mark);
      take({ x: mark.x + mark.width, y: mark.y + mark.height });
    } else for (const p of mark.points) take(p, mark.kind === "brush" ? mark.size / 2 : 0);
  return Number.isFinite(x) ? rectangle({ x, y }, { x: right, y: bottom }, size) : { x: 0, y: 0, width: 0, height: 0 };
}
