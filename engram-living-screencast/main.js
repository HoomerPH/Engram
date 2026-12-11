import { clamp, seg, eo, ei, hash } from '/core/lib.js';
import * as UI from './ui.js';
import * as CW from './pip.js';
import * as FM from './film.js';

const Q = new URLSearchParams(location.search), NOSUBS = Q.has('nosubs');
const wL = document.getElementById('wL'), wD = document.getElementById('wD'), spr = document.getElementById('spr'), hudEl = document.getElementById('hud');
const mbg = document.getElementById('mbg'), mbw = document.getElementById('mbw');

const words = await (await fetch('voices/words.json')).json();
words.__dur = await (await fetch('voices/dur.json')).json();
FM.build(words);
window.DUR = FM.DUR;
window.EV = FM.EV.slice().sort((a, b) => a.t - b.t);
window.SUBS = FM.SUBS.map(s => ({ t0: s.t0, t1: s.t1, text: s.text.replace(/[{}]/g, '') }));
window.T = FM.T;

const tf = ([cx, cy, z]) => `translate(960px,540px) scale(${z}) translate(${-cx}px,${-cy}px)`;
function render(t) {
  const F = FM.frame(t), [cx, cy, z] = F.cam;
  const html = UI.desk(F.desk) + (F.app ? UI.appWin(F.app, t) : '') + (F.extra || '');
  const D = F.theme || { dark: false, rev: null };
  let base, over = null;
  if (D.rev && D.rev.p > 0 && D.rev.p < 1) { base = D.rev.toDark ? wL : wD; over = D.rev.toDark ? wD : wL; }
  else base = D.dark ? wD : wL;
  base.innerHTML = html; base.style.display = ''; base.style.clipPath = ''; base.style.zIndex = 1;
  if (over) { over.innerHTML = html; over.style.display = ''; over.style.clipPath = ''; over.style.zIndex = 2; }
  (base === wL ? wD : wL).style.display = over ? '' : 'none';
  if (!over) (base === wL ? wD : wL).style.display = 'none';
  for (const el of [wL, wD, spr]) el.style.transform = tf(F.cam);
  const cache = {};
  const A = (key, fx = .5, fy = 0) => { const el = cache[key] !== undefined ? cache[key] : (cache[key] = base.querySelector(`[data-a="${key}"]`));
    if (!el) return null; const r = el.getBoundingClientRect(); return { x: (r.left + r.width * fx - 960) / z + cx, y: (r.top + r.height * fy - 540) / z + cy, w: r.width / z, h: r.height / z }; };
  if (over) { const c = A('themebtn', .5, .5) || { x: 960, y: 540 }; over.style.clipPath = `circle(${20 + 3200 * ei(D.rev.p) ** .8}px at ${c.x}px ${c.y}px)`; }
  const [px, py, pz] = FM.camAt(t - 1 / 24), vx = (cx - px) * z, vy = (cy - py) * z;
  const bx = Math.min(36, Math.max(0, Math.abs(vx) - 30) * .3), by = Math.min(36, Math.max(0, Math.abs(vy) - 30) * .3);
  const mb = bx > .6 || by > .6; mbg.setAttribute('stdDeviation', `${bx.toFixed(2)} ${by.toFixed(2)}`);
  mbw.style.filter = mb ? 'url(#mb)' : ''; window.DBG = { bx, by, vx, vy, cam: F.cam };
  spr.innerHTML = sprites(F, t, A, z) + F.fx.map(f => f(A)).join('');
  hud(F, t, A, z, cx, cy);
}
function sprites(F, t, A, z) {
  const T = FM.T; let h = '';
  const draw = (act, tag) => {
    const c = act.eval(t, A, F); if (!c) return null;
    h += CW.sprite(c);
    const s = act.seg(t);
    if (s && s.pencil) h += CW.PENCIL(c.flip ? c.x - 9 * c.px - 6 * c.px : c.x + 6 * c.px, c.y - 7 * c.px, c.px);
    if (s && s.dash) h += CW.speedlines(c.x, c.y, 1, seg(t, s.t0, s.t1) * .8 + .1, 4);
    for (const j of act.jumps) if (t >= j.t1 && t < j.t1 + .4) { const L = act.eval(j.t1 + .001, A, F); if (L) h += CW.dust(L.x, L.y, seg(t, j.t1, j.t1 + .4), Math.max(3, L.px * .7), 6, j.t1 * 10); }
    return c;
  };
  const c1 = draw(F.actors[0]), c2 = draw(F.actors[1]);
  if (c1) {
    const top = c1.y - c1.px * 12;
    if (t > T.land0 && t < T.land0 + .7) h += CW.BANG(c1.x - 3 * c1.px + 60, top - 70, 5, 1 - seg(t, T.land0 + .5, T.land0 + .7));
    if (t > T.saved && t < T.saved + .9) { const k = seg(t, T.saved, T.saved + .9); h += CW.CHECK(c1.x + 50, top - 34, 5, 1 - seg(t, T.saved + .6, T.saved + .9)); h += CW.SPARK(c1.x - 80 - k * 24, top - 10 - k * 16, 6, '#F2C14E', 1 - k); }
    if (t > T.memLand && t < T.memLand + .9) { const k = seg(t, T.memLand, T.memLand + .9); h += CW.SPARK(c1.x - 58 - k * 20, top + 18 - k * 14, 6, '#F2C14E', 1 - k) + CW.SPARK(c1.x + 58 + k * 20, top + 8 - k * 14, 5, '#F2C14E', 1 - k); }
    if (t > T.approveClick && t < T.approveClick + .9) { const k = seg(t, T.approveClick, T.approveClick + .9); h += CW.HEART(c1.x + 40 + k * 16, top - 20 - k * 50, 5, 1 - k * k); for (let i = 0; i < 5; i++) { const a = i / 5 * Math.PI * 2 + .3; h += CW.SPARK(c1.x + Math.cos(a) * (30 + k * 60), c1.y - 20 + Math.sin(a) * (20 + k * 40), 4, '#F2C14E', 1 - k); } }
    if (t > T.conf1 && t < T.conf1 + .8) h += CW.CHECK(c1.x + 50, top - 34, 5, 1 - seg(t, T.conf1 + .5, T.conf1 + .8));
    if (t > T.cardT + 1.4 && t < T.fade) h += CW.DOTS(c1.x + 60, top - 26, 5, 1 + Math.floor((t - T.cardT) * .8) % 3);
  }
  const burst = (x, y, k, n = 14) => { let s = ''; for (let i = 0; i < n; i++) { const a = hash(i * 2.3) * Math.PI * 2, r = (20 + hash(i * 7.7) * 70) * eo(k), sz = 7 * (1 - k * .6);
    s += `<div style="position:absolute;left:${x + Math.cos(a) * r}px;top:${y + Math.sin(a) * r * .7}px;width:${sz}px;height:${sz}px;background:${i % 3 ? CW.CLAY : '#F2C14E'};opacity:${1 - k}"></div>`; } return s; };
  if (t > T.approveClick + .05 && t < T.approveClick + .55 && c1) h += burst(c1.x, c1.y - 30, seg(t, T.approveClick + .05, T.approveClick + .55));
  const cu = F.cursor.eval(t, A);
  if (cu) {
    if (cu.sp > 900) for (let i = 1; i <= 4; i++) { const g = F.cursor.eval(t - i * .012, A); if (g) h += cursorSvg(g.x, g.y, 1, cu.op * .16 * (5 - i) / 4, z); }
    if (cu.ring > 0) h += `<div class="ring" style="left:${cu.x - 26 * cu.ring - 4}px;top:${cu.y - 26 * cu.ring - 4}px;width:${52 * cu.ring + 8}px;height:${52 * cu.ring + 8}px;opacity:${(1 - cu.ring) * .8};border-width:${3 / z}px"></div>`;
    h += cursorSvg(cu.x, cu.y, cu.sc, cu.op, z);
  }
  return h;
}
const cursorSvg = (x, y, sc, op, z) => { const s = 1.6 * sc / z;
  return `<svg style="position:absolute;left:${x - 2 * s}px;top:${y - 2 * s}px;opacity:${op};filter:drop-shadow(0 ${2 / z}px ${3 / z}px rgba(0,0,0,.3))" width="${22 * s}" height="${30 * s}" viewBox="0 0 22 30"><path d="M2 2 L2 24 L7.5 18.5 L11 27 L15 25.2 L11.6 17 L19 17 Z" fill="#000" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"/></svg>`; };

function hud(F, t, A, z, cx, cy) {
  const H = F.hud; let h = '';
  const scr = p => ({ x: (p.x - cx) * z + 960, y: (p.y - cy) * z + 540 });
  if (H.spot) { const p = A(H.spot.key, .5, .5); if (p) { const s = scr(p), r = Math.max(p.w, p.h) * z * .9 + 40;
    h += `<div class="spot" style="opacity:${H.spot.op};background:radial-gradient(ellipse ${r * 1.6}px ${r}px at ${s.x}px ${s.y}px, transparent 60%, rgba(31,42,68,.35) 100%)"></div>`; } }
  if (H.toast) { const p = A(H.toast.key, .5, 1.06); if (p) { const s = scr(p); h += `<div class="toast" style="left:${s.x - 190}px;top:${s.y}px;opacity:${H.toast.op}">${H.toast.text}</div>`; } }
  if (H.chap && !H.wipe) h += `<div class="chap" style="opacity:${H.chap.op}"><b>${H.chap.no}</b>${H.chap.nm}</div>`;
  if (H.keys) h += `<div class="keys" style="opacity:${H.keys.op};transform:translateY(${H.keys.y}px)">${H.keys.keys.map(k => `<i class="${H.keys.dn ? 'dn' : ''}">${k}</i>`).join('')}<span>${H.keys.label}</span></div>`;
  if (H.cap && !NOSUBS) h += `<div class="cap" style="opacity:${H.cap.op};transform:translate(-50%,${H.cap.y}px)">${H.cap.text.replace(/\{([^}]*)\}/g, '<em>$1</em>')}</div>`;
  if (H.wipe) h += wipe(H.wipe, t);
  if (H.fade) h += `<div class="fade" style="opacity:${H.fade}"></div>`;
  if (t < .5) h += `<div class="fade" style="opacity:${1 - eo(t / .5)}"></div>`;
  hudEl.innerHTML = h;
}
function wipe(W, t) {
  const S = 60, cols = 32, rows = 18, p = W.p; let s = '<div class="wipe">';
  const pal = ['#304B8E', '#4688BD', '#5E7FB8'];
  for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) {
    const d = (c / cols) * .55 + ((rows - r) / rows) * .2 + hash(c * 13.1 + r * 7.7) * .12;
    const a = clamp((p / .42 - d) / .18), b = clamp(((p - .55) / .42 - d) / .18), k = a * (1 - b);
    if (k <= 0) continue; const sz = S * k;
    s += `<b style="left:${c * S + (S - sz) / 2}px;top:${r * S + (S - sz) / 2}px;width:${sz + .5}px;height:${sz + .5}px;background:${pal[Math.floor(hash(c * 3.7 + r * 11.3) * 3)]}"></b>`;
  }
  const lo = clamp(Math.min((p - .3) / .12, (.82 - p) / .1));
  if (lo > 0) {
    s += `<div class="wlabel" style="opacity:${lo};transform:translateY(calc(-50% + ${(1 - lo) * 16}px))"><div class="no">${W.no}</div><div class="nm">${W.nm}</div></div>`;
    const x = 300 + p * 1320; s += CW.sprite({ x, y: 790, px: 6, legs: Math.floor(t * 12) % 2 ? 'walkA' : 'walkB', op: lo }).replaceAll(CW.CLAY, '#F0EFE0').replaceAll(CW.CLAY_D, '#C9D4EC').replaceAll(CW.BELLY, '#304B8E');
  }
  return s + '</div>';
}
window.TEXTS = (t) => {
  // Designed reading pieces only (headings, rules, end card). Captions/toasts/tool rows are
  // transient by design and timed by speech (checked via the .srt, per core/README).
  const out = []; const seen = new Set();
  const slug = s => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').slice(0, 44);
  const add = (el, prefix) => { if (seen.has(el)) return; seen.add(el);
    const txt = (el.textContent || '').replace(/\s+/g, ' ').trim(); if (!txt) return;
    const r = el.getBoundingClientRect();
    if (r.left < 16 || r.top < 16 || r.right > 1904 || r.bottom > 1064 || r.width < 4 || r.height < 4) return;
    out.push({ id: prefix + ':' + slug(txt), text: txt, x0: r.left, y0: r.top, x1: r.right, y1: r.bottom }); };
  const base = wL;
  base.querySelectorAll('.ntitle').forEach(el => add(el, 'title'));
  base.querySelectorAll('.pagehead').forEach(el => add(el, 'head'));
  base.querySelectorAll('.trow .rule').forEach(el => add(el, 'rule'));
  const fir = base.querySelector('.irow .rule'); if (fir) add(fir, 'rule');   // second inbox row is dressing, not a reading beat
  base.querySelectorAll('.termcard').forEach(el => add(el, 'term'));
  return out;
};
window.render = render;
await document.fonts.load('16px Inter'); await document.fonts.load('40px News'); await document.fonts.load('italic 40px News'); await document.fonts.load('14px Mono');
render(+(Q.get('t') || 0));
window.READY = true;