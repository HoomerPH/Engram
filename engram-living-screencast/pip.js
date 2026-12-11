// Pip: original pixel mascot for Engram. 16x12 square-pixel grid — a little coral memory
// block with antennae and a cream belly. The agent made visible: it stands on top edges
// of real UI elements, acts out reads/writes/approvals, and shares the pixel grid with
// its props (pencil, sparkles, heart, dust). Colours are export-named CLAY/CLAY_D for the
// engine in main.js; the hue (coral #E4572E) is deliberately absent from Engram's palette.
export const CLAY = '#E4572E', CLAY_D = '#B23E1E', EYE = '#26221F', BELLY = '#FFE9D2';

// returns [[c, r, kind]], kind: 1 body 2 eye 3 belly/antenna tip
export function grid({ eyes = 'n', arms = 'down', legs = 'stand' } = {}) {
  const P = new Map(), put = (c, r, v = 1) => P.set(c + ',' + r, v);
  for (let r = 1; r <= 8; r++) for (let c = 3; c <= 12; c++) put(c, r);
  put(4, 0, 2); put(11, 0, 2);
  for (let c = 6; c <= 9; c++) put(c, 7, 3);
  if (arms === 'up') for (const r of [1, 2, 3, 4]) { put(1, r); put(2, r); put(13, r); put(14, r); }
  else if (arms === 'wave') { for (const r of [5, 6]) { put(1, r); put(2, r); } for (const r of [1, 2, 3, 4]) { put(13, r); put(14, r); } }
  else if (arms === 'tuck') { }
  else for (const r of [5, 6]) for (const c of [1, 2, 13, 14]) put(c, r);
  const L = { stand: [[4, 2], [6, 2], [9, 2], [11, 2]], walkA: [[4, 2], [6, 1], [9, 2], [11, 1]], walkB: [[4, 1], [6, 2], [9, 1], [11, 2]],
    tuck: [[4, 1], [6, 1], [9, 1], [11, 1]], none: [] }[legs];
  for (const [c, h] of L) for (let r = 9; r < 9 + h; r++) put(c, r);
  const E = { n: [[5,3],[6,3],[5,4],[6,4],[9,3],[10,3],[9,4],[10,4]], r: [[6,3],[7,3],[6,4],[7,4],[10,3],[11,3],[10,4],[11,4]], l: [[4,3],[5,3],[4,4],[5,4],[8,3],[9,3],[8,4],[9,4]],
    u: [[5,2],[6,2],[5,3],[6,3],[9,2],[10,2],[9,3],[10,3]], d: [[5,4],[6,4],[5,5],[6,5],[9,4],[10,4],[9,5],[10,5]],
    blink: [[5,4],[9,4]], happy: [[5,2],[6,2],[5,3],[6,3],[9,2],[10,2],[9,3],[10,3]], wide: [[5,2],[5,3],[5,4],[10,2],[10,3],[10,4]],
    shut: [[4,4],[5,4],[6,4],[9,4],[10,4],[11,4]] }[eyes];
  for (const [c, r] of E) put(c, r, 2);
  return [...P].map(([k, v]) => { const [c, r] = k.split(',').map(Number); return [c, r, v]; });
}
const COL = v => v === 2 ? EYE : v === 3 ? BELLY : CLAY;
export function sprite({ x, y, px = 7, flip = false, sq = 0, rot = 0, op = 1, shadow = 0, ...pose }) {
  const G = grid(pose); let s = '';
  for (let [c, r, v] of G) { if (flip) c = 15 - c; s += `<rect x="${c}" y="${r}" width="1.04" height="1.04" fill="${COL(v)}"/>`; }
  for (let c = 3; c <= 12; c++) s += `<rect x="${c}" y="8" width="1.04" height="1.04" fill="${CLAY_D}" opacity=".55"/>`;
  const sy = 1 - sq, sx = 1 + sq * .7, w = 16 * px * sx, h = 12 * px * sy;
  const sh = shadow > 0 ? `<div style="position:absolute;left:${x - 6 * px}px;top:${y - px * .4}px;width:${12 * px}px;height:${px * .8}px;border-radius:50%;background:rgba(0,0,0,${.16 * shadow})"></div>` : '';
  return sh + `<svg class="px" viewBox="0 0 16 12" width="${w}" height="${h}" style="left:${x - w / 2}px;top:${y - h}px;opacity:${op};transform:rotate(${rot}rad);transform-origin:50% 60%" shape-rendering="crispEdges">${s}</svg>`;
}
export function pixels(o) {
  const { x, y, px = 7, flip = false } = o;
  return grid(o).map(([c, r, v]) => ({ x: x + ((flip ? 15 - c : c) - 8 + .5) * px, y: y + (r - 12 + .5) * px, v }));
}
export function pixart(rows, { x, y, px = 7, pal, op = 1 }) {
  let s = ''; rows.forEach((row, r) => [...row].forEach((ch, c) => { if (pal[ch]) s += `<rect x="${c}" y="${r}" width="1.04" height="1.04" fill="${pal[ch]}"/>`; }));
  const W = rows[0].length, H = rows.length;
  return `<svg class="px" viewBox="0 0 ${W} ${H}" width="${W * px}" height="${H * px}" style="left:${x}px;top:${y}px;opacity:${op}" shape-rendering="crispEdges">${s}</svg>`;
}
export const BANG = (x, y, px = 6, op = 1) => pixart(['.kkk.', 'kwwwk', 'kwkwk', 'kwkwk', 'kwwwk', 'kwkwk', 'kwwwk', '.kkk.', '..k..'], { x, y, px, op, pal: { w: '#fff', k: EYE } });
export const DOTS = (x, y, px = 6, n = 3, op = 1) => n < 1 ? '' : pixart(['kk.kk.kk'.slice(0, n * 3 - 1), 'kk.kk.kk'.slice(0, n * 3 - 1)], { x, y, px, op, pal: { k: EYE } });
export const PENCIL = (x, y, px = 6, op = 1) => pixart(['......kk', '.....yyk', '....yyy.', '...yyy..', '..yyy...', '.pyy....', 'ppy.....', 'k.......'], { x, y, px, op, pal: { y: '#F2C14E', k: EYE, p: '#E8A898' } });
export const SPARK = (x, y, px = 6, col = '#F2C14E', op = 1) => pixart(['..y..', '..y..', 'yy.yy', '..y..', '..y..'], { x: x - 2.5 * px, y: y - 2.5 * px, px, op, pal: { y: col } });
export const HEART = (x, y, px = 5, op = 1) => pixart(['.rr.rr.', 'rrrrrrr', 'rrrrrrr', '.rrrrr.', '..rrr..', '...r...'], { x: x - 3.5 * px, y: y - 3 * px, px, op, pal: { r: '#E0543A' } });
export const CHECK = (x, y, px = 6, op = 1) => pixart(['.....g', '....gg', 'g..gg.', 'gggg..', '.gg...'], { x, y, px, op, pal: { g: '#2F9E4F' } });
export const SWEAT = (x, y, px = 5, op = 1) => pixart(['.b.', 'bbb', 'bbb', '.b.'], { x, y, px, op, pal: { b: '#7FB6E8' } });
export function dust(x, y, t, px = 5, n = 6, seed = 1) {
  if (t <= 0 || t >= 1) return ''; let s = '';
  for (let i = 0; i < n; i++) {
    const side = i % 2 ? 1 : -1, k = (i >> 1) + 1, e = 1 - Math.pow(1 - t, 2);
    const dx = side * (18 + k * 16 + ((seed * 7 + i * 13) % 9)) * e, dy = -(8 + k * 5) * Math.sin(Math.PI * t * .9);
    const sz = px * (1 - t * .7);
    s += `<div style="position:absolute;left:${x + dx - sz / 2}px;top:${y + dy - sz}px;width:${sz}px;height:${sz}px;background:#CFC7B6;opacity:${1 - t}"></div>`;
  }
  return s;
}
export function speedlines(x, y, dir, t, px = 5) {
  if (t <= 0 || t >= 1) return ''; let s = '';
  for (let i = 0; i < 4; i++) {
    const len = (3 + (i % 2) * 3) * px, off = (i * 23 + 11) % 60 - 30;
    s += `<div style="position:absolute;left:${x - dir * (40 + i * 12) - (dir > 0 ? len : 0)}px;top:${y - 40 + off}px;width:${len}px;height:${px}px;background:${CLAY};opacity:${(1 - t) * .7}"></div>`;
  }
  return s;
}