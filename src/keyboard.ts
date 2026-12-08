// The keyboard lies flat on the table facing Momo: the space bar row is the far side
// (nearest Momo, top of the picture) and the board widens toward the viewer.
const left = (y: number) => 160 - (y - 300) * 0.3;
const right = (y: number) => 304 + (y - 300) * 0.3;

export interface Key { x: number; y: number; w: number }
export const KEY_H = 6.5;
export const keys: Key[] = (() => {
  const list: Key[] = [];
  const spaceY = 304;
  const l0 = left(spaceY) + 7;
  const w0 = right(spaceY) - 7 - l0;
  list.push({ x: l0, y: spaceY, w: w0 * 0.16 });
  list.push({ x: l0 + w0 * 0.2, y: spaceY, w: w0 * 0.6 });
  list.push({ x: l0 + w0 * 0.84, y: spaceY, w: w0 * 0.16 });
  for (const [y, count] of [[313, 12], [322, 12], [331, 13]] as const) {
    const l = left(y) + 7;
    const r = right(y) - 7;
    const gap = 2.5;
    const w = (r - l - (count - 1) * gap) / count;
    for (let i = 0; i < count; i++) list.push({ x: l + i * (w + gap), y, w });
  }
  return list;
})();

export const boardTop = `M${left(300)} 300 L${right(300)} 300 L${right(340)} 340 L${left(340)} 340 Z`;
export const boardEdge = `M${left(340)} 340 L${right(340)} 340 L${right(340)} 350 Q${right(340)} 354 ${right(340) - 4} 354 L${left(340) + 4} 354 Q${left(340)} 354 ${left(340)} 350 Z`;

