// Engram living-screencast timeline: VO word anchors, camera, Pip (mascot) performance,
// cursor, UI state, sound events. One continuous take inside the screen; chapters are
// pixel wipes. Every visual beat hangs off a spoken word (W/WE use ASR word timestamps).
import { clamp, lerp, seg, ss, eio, eo, ei, back, hash } from '/core/lib.js';
import { WIN } from './ui.js';
import * as CW from './pip.js';

export const BPM = 104, B = 60 / BPM;
export const DUR = 86.0;
export const VO = { v01: 2.4, v02: 6.0, v03: 10.2, v04: 18.0, v05: 26.2, v06: 33.8, v07: 42.2, v08: 47.4, v09: 54.2, v10: 61.8, v11: 69.6, v12: 76.6 };
const LINES = {}; let WORDS = {};
const nrm = s => s.toLowerCase().replace(/[^a-z0-9@]/g, '');
export const W = (id, word, n = 0) => { const ws = WORDS[id] || []; let k = 0;
  for (const [w, a] of ws) if (nrm(w) === nrm(word) && k++ === n) return VO[id] + Math.max(0, a);
  throw new Error(`word ${word} not in ${id}`); };
export const WE = (id, word, n = 0) => { const ws = WORDS[id] || []; let k = 0;
  for (const [w, , b] of ws) if (nrm(w) === nrm(word) && k++ === n) return VO[id] + b;
  throw new Error(`word ${word} not in ${id}`); };

export const EV = [];
const ev = (t, type, o = {}) => EV.push({ t: +t.toFixed(3), type, ...o });

function typing(t0, text, cps = 14, seed = 1, kind = 'key') {
  const T = []; let t = t0;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i], r = hash(seed * 31 + i * 7.3);
    t += (1 / cps) * (.55 + r * .9) + (ch === ' ' ? .03 : 0) + (',.'.includes(text[i - 1] || '') ? .12 : 0);
    T.push(t); ev(t, kind, { v: .6 + r * .4, sp: ch === ' ' ? 1 : 0 });
  }
  return T;
}
const typed = (T, text, t) => { let n = 0; while (n < T.length && T[n] <= t) n++; return text.slice(0, n); };

const EASE = { eio, ss, eo, whip: x => { x = clamp(x); return x < .5 ? 16 * x ** 5 : 1 - (-2 * x + 2) ** 5 / 2; } };
const CAM0 = [960, 540, 1.32], MOVES = [];
const cam = (t0, d, to, e = 'eio') => MOVES.push({ t0, d, to, e });
export function camAt(t) {
  let v = CAM0.slice(); v[2] = Math.log(v[2]);
  for (const m of MOVES) { if (t <= m.t0) break; const p = EASE[m.e]((t - m.t0) / m.d);
    v = [lerp(v[0], m.to[0], p), lerp(v[1], m.to[1], p), lerp(v[2], Math.log(m.to[2]), p)]; }
  return [v[0] + Math.sin(t * .7) * 1.2, v[1] + Math.sin(t * .53 + 1) * .9, Math.exp(v[2])];
}

class Actor {
  constructor(px = 7) { this.px = px; this.segs = []; this.jumps = []; this.fx = []; }
  add(s) { this.segs.push(s); return this; }
  stand(t0, t1, at, o = {}) { return this.add({ k: 'stand', t0, t1, at, ...o }); }
  walk(t0, t1, from, to, o = {}) { for (let t = t0 + .06; t < t1; t += .11) ev(t, 'step', { v: .5 }); return this.add({ k: 'walk', t0, t1, from, to, ...o }); }
  jump(t0, t1, from, to, h = 120, o = {}) { this.jumps.push({ t0, t1 }); ev(t0 - .02, 'jump', { d: t1 - t0 }); ev(t1, 'land', { v: o.big ? 1 : .6 }); return this.add({ k: 'jump', t0, t1, from, to, h, ...o }); }
  hide(t0, t1) { return this.add({ k: 'hide', t0, t1 }); }
  seg(t) { let s = null; for (const x of this.segs) { if (x.t0 <= t && t < x.t1) return x; if (x.t0 <= t) s = x; } return s; }
  eval(t, A, ctx) {
    const s = this.seg(t); if (!s || s.k === 'hide') return null;
    const px = s.px || this.px; let pos, legs = 'stand', flip = s.flip || false, sq = 0, rot = 0, arms = 'down', eyes = 'n';
    const P = f => typeof f === 'function' ? f(A, t) : f;
    if (s.k === 'stand') { pos = P(s.at); }
    if (s.k === 'walk') { const a = P(s.from), b = P(s.to); if (!a || !b) return null; const p = (s.ease || ss)(seg(t, s.t0, s.t1));
      pos = { x: lerp(a.x, b.x, p), y: lerp(a.y, b.y, p) }; legs = Math.floor(t * 9) % 2 ? 'walkA' : 'walkB'; flip = b.x < a.x; }
    if (s.k === 'jump') { const a = P(s.from), b = P(s.to); if (!a || !b) return null; const p = seg(t, s.t0, s.t1);
      const ap = Math.min(a.y, b.y) - s.h;
      const x = lerp(a.x, b.x, p);
      const cy = 2 * ap - (a.y + b.y) / 2; const y = (1 - p) ** 2 * a.y + 2 * (1 - p) * p * cy + p * p * b.y;
      pos = { x, y }; legs = 'tuck'; flip = b.x < a.x - 2 ? true : b.x > a.x + 2 ? false : flip;
      sq = p < .5 ? -.22 * (1 - p * 2) : -.12 * (p * 2 - 1); arms = 'up'; }
    if (!pos) return null;
    for (const j of this.jumps) {
      if (t >= j.t0 - .14 && t < j.t0) sq = Math.max(sq, .28 * ss(seg(t, j.t0 - .14, j.t0)));
      if (t >= j.t1 && t < j.t1 + .22) { const k = seg(t, j.t1, j.t1 + .22); sq = .34 * (1 - k) * Math.cos(k * 7); }
    }
    if (s.k === 'stand' && !s.still) { const bp = ((t % B) + B) % B; if (bp < .12) sq += .07 * Math.sin(bp / .12 * Math.PI); }
    const bl = Math.floor(t / 2.9), bt = t - bl * 2.9 - hash(bl * 3.7 + this.px) * 2;
    if (bt > 0 && bt < .1) eyes = 'blink';
    if (s.eyes) { const e = typeof s.eyes === 'function' ? s.eyes(t, A, ctx) : s.eyes; if (e && !(eyes === 'blink' && (e === 'n' || e === 'l' || e === 'r'))) eyes = e; }
    if (s.arms) arms = typeof s.arms === 'function' ? s.arms(t) : s.arms;
    if (s.legs) legs = s.legs;
    if (s.sq) sq += s.sq(t);
    const x = Math.round(pos.x / (px / 2)) * (px / 2);
    return { x, y: pos.y, px, flip, sq, rot, legs, arms, eyes, op: s.op ? s.op(t) : 1, shadow: s.k === 'jump' ? 0 : 1 };
  }
}

class Cursor {
  constructor() { this.moves = []; this.clicks = []; this.vis = []; }
  show(t0, t1) { this.vis.push([t0, t1]); return this; }
  move(t0, t1, to, arc = 40) { this.moves.push({ t0, t1, to, arc }); return this; }
  click(t) { this.clicks.push(t); ev(t, 'click'); return this; }
  eval(t, A) {
    let op = 0; for (const [a, b] of this.vis) op = Math.max(op, Math.min(seg(t, a, a + .15), 1 - seg(t, b - .2, b)));
    if (op <= 0) return null;
    let p = null, prev = null;
    for (const m of this.moves) { const to = m.to(A, t); if (!to) continue;
      if (t < m.t0) break;
      if (!prev) { p = to; prev = to; continue; }
      const k = seg(t, m.t0, m.t1), e = eio(k); const from = prev;
      const dx = to.x - from.x, dy = to.y - from.y, L = Math.hypot(dx, dy) || 1;
      p = { x: lerp(from.x, to.x, e) - dy / L * m.arc * Math.sin(Math.PI * e), y: lerp(from.y, to.y, e) + dx / L * m.arc * Math.sin(Math.PI * e), sp: Math.abs(Math.sin(Math.PI * k)) * L / (m.t1 - m.t0) };
      prev = k >= 1 ? to : from; if (k < 1) break; }
    if (!p) return null;
    let sc = 1, ring = 0; for (const c of this.clicks) { if (t >= c && t < c + .1) sc = .82; if (t >= c && t < c + .45) ring = seg(t, c, c + .45); }
    return { ...p, op, sc, ring };
  }
}

const at = (key, fx = .5, fy = 0, dx = 0, dy = 0) => { let last = null; return A => { const p = A(key, fx, fy); if (p) last = { x: p.x + dx, y: p.y + dy }; return last; }; };
const pt = (x, y) => () => ({ x, y });

export const SUBS = [], T = {};
let C, C2, CUR;
let TY = {};
const confAt = t => .58 + .25 * eo(seg(t, T.conf0, T.conf1));
const beatCeil = t => Math.ceil(t / B - 1e-6) * B;

export function build(words) {
  WORDS = words; EV.length = 0; MOVES.length = 0;
  C = new Actor(7); C2 = new Actor(6); CUR = new Cursor();
  const cap = { v01: "Your notes shouldn't live in someone else's {cloud}.",
    v02: "And your agents shouldn't forget everything between {sessions}.",
    v03: "Meet {Engram}: one shared memory, on your machine, that you and your agents read and write {together}.",
    v04: "It opens on plain {markdown}. You write, it autosaves, and the file on disk is the source of {truth}.",
    v05: "Then your agent writes back, over {MCP}, and the memory lands right here, on this {note}.",
    v06: "Correct it once, and Engram doesn't file a rule. It {proposes} a taste, with a confidence you can {inspect}.",
    v07: "Nothing sticks {silently}. It waits in your inbox, until you approve it.",
    v08: "{Approve} it, and it's yours. Visible, editable, {pinned}, and still just local files.",
    v09: "No account. No cloud memory. Just a vault, a graph, and an agent that finally {remembers}.",
    v10: 'And your notes link to each other. Open the {graph}, and the whole vault is right there.',
    v11: 'Hover a note, and its connections light up. This is the memory your agent {reads}.',
    v12: "Run it on your machine." };
  const dur = words.__dur;
  for (const [id, t] of Object.entries(VO)) { ev(t, 'vo', { id }); if (cap[id]) SUBS.push({ id, t0: t - .05, t1: t + dur[id] + .6, text: cap[id] }); }

  // ═════ A. hook: rebellion lines over the app; Pip drops from the wordmark, lands on the title
  T.land0 = Math.ceil((WE('v01', 'cloud') + .05) / B - 1e-6) * B; ev(T.land0, 'hit');  // land on the beat grid, just after "cloud" (no chirps: they'd mask it)
  cam(0, 3.0, [720, 405, 1.28], 'ss');
  cam(W('v03', 'Meet') - .2, 1.6, [800, 380, 1.55], 'eio');
  T.titleT = W('v03', 'Meet') + .12;
  C.hide(0, T.land0 - .5)
   .jump(T.land0 - .5, T.land0, pt(320, 6), at('win', .12, 0), 10, { big: true })
   .stand(T.land0, T.titleT - .35, at('win', .12, 0), { eyes: t => t < T.land0 + .6 ? 'wide' : 'd' })
   .jump(T.titleT - .35, T.titleT, at('win', .12, 0), at('title', .6, 0), 190, { px: 8 })
   .stand(T.titleT, T.titleT + 1.8, at('title', .6, 0), { px: 8, eyes: 'happy', arms: 'up' })
   .jump(T.titleT + 1.8, T.titleT + 2.25, at('title', .6, 0), at('prose', .04, 0), 70, { px: 7 })
   .stand(T.titleT + 2.25, 17.6, at('prose', .04, 0), { eyes: 'd' });

  // ═════ B. 01 Write: user types a line, autosave lands (18.0–26.2)
  T.wipe1 = 17.4;
  cam(17.6, .5, [920, 540, 1.5], 'eio');
  T.click1 = W('v04', 'write') - .35;
  CUR.show(T.click1 - .5, T.click1 + .5).move(T.click1 - .5, T.click1 - .5, pt(900, 700)).move(T.click1 - .45, T.click1 - .04, at('editline', .3, .5), 30).click(T.click1);
  T.wr0 = W('v04', 'write') + .25;
  TY.wr = typing(T.wr0, 'Launch film: one loop — write, remember, approve.', 13, 5);
  T.saved = TY.wr[TY.wr.length - 1] + .55; ev(T.saved, 'ding');
  cam(T.saved - .2, 1.2, [980, 560, 1.55], 'ss');
  C.jump(17.6, 18.1, at('prose', .04, 0), at('prose', .5, 0), 44, { px: 7 })
   .stand(18.1, T.saved - .45, at('prose', .5, 0), { eyes: 'd' })
   .jump(T.saved - .45, T.saved, at('prose', .5, 0), at('save', .5, 0), 90)
   .stand(T.saved, 25.9, at('save', .5, 0), { eyes: t => t < T.saved + .7 ? 'happy' : 'u', arms: t => t < T.saved + .9 ? 'up' : 'down' });

  // ═════ C. 02 Agent remembers: MCP write lands in the context panel (26.2–33.8)
  T.wipe2 = 25.8;
  T.mem0 = W('v05', 'writes') + .85; ev(T.mem0, 'pop');   // agent loads context() first (HUD chip), then writes
  T.memLand = W('v05', 'lands') + .05; ev(T.memLand, 'ding'); ev(T.memLand, 'hit');
  T.memSettle = T.memLand + 1.6;
  cam(25.9, .45, [1620, 480, 1.62], 'whip'); ev(T.mem0 - .05, 'whoosh', { d: 1 });
  cam(W('v05', 'note') - .1, 1.0, [1600, 490, 1.5], 'ss');
  C.jump(25.9, 26.5, at('save', .5, 0), at('mem-0', .06, 0), 120, { px: 6 })
   .stand(26.5, T.memLand - .15, at('mem-0', .06, 0), { px: 6, eyes: t => t < T.mem0 ? 'r' : 'd' })
   .walk(T.memLand - .15, T.memLand + .65, at('mem-0', .06, 0), at('mem-0', .8, 0), { px: 6, ease: x => x, eyes: 'd' })
   .stand(T.memLand + .65, 33.5, at('mem-0', .8, 0), { px: 6, eyes: t => t < T.memLand + 1.4 ? 'happy' : 'l', arms: t => t < T.memLand + 1.4 ? 'up' : 'down' });

  // ═════ D. 03 Taste proposed: correction in the note, confidence on the Taste page (33.8–42.2)
  T.wipe3 = 33.4;
  T.correct = W('v06', 'Correct') + .15; ev(T.correct, 'key', { v: 1 });
  T.tasteScr = W('v06', 'proposes') + .9; ev(T.tasteScr, 'pane'); ev(T.tasteScr - .08, 'whoosh', { d: 1 });
  T.conf0 = T.tasteScr + .5; T.conf1 = T.conf0 + 1.8;
  for (let i = 0; i < 5; i++) ev(T.conf0 + i * .38, 'conf', { v: .5 + i * .12 });
  cam(33.5, .5, [830, 490, 1.48], 'whip');
  cam(T.tasteScr - .1, .5, [830, 500, 1.45], 'whip');
  cam(T.conf1, 1.0, [830, 500, 1.38], 'ss');
  CUR.show(T.correct - .8, T.correct + .45).move(T.correct - .8, T.correct - .8, pt(1500, 600)).move(T.correct - .75, T.correct - .03, at('editline', .55, .5), 24).click(T.correct);
  const confPt = fx => A => { const p = A('confbar', fx, 0); return p; };
  C.jump(33.5, 34.0, at('mem-0', .8, 0), at('prose', .5, 0), 140, { px: 6 })
   .stand(34.0, T.tasteScr + .6, at('prose', .5, 0), { px: 6, eyes: 'd' })
   .jump(T.tasteScr + .6, T.tasteScr + 1.05, at('prose', .5, 0), confPt(0), 120, { px: 6 })
   .walk(T.conf0 + .15, T.conf1 + .1, confPt(0), A => { const p = A('confbar', confAt(T.conf1 + .1), 0); return p; }, { px: 6, ease: x => x, eyes: 'd' })
   .stand(T.conf1 + .1, 42.0, A => { const p = A('confbar', confAt(99), 0); return p; }, { px: 6, eyes: t => t < T.conf1 + .8 ? 'happy' : 'r', arms: t => t < T.conf1 + .8 ? 'up' : 'down' });

  // ═════ E. 04 You approve: inbox spotlight, click, pinned (42.2–54.2)
  T.wipe4 = 41.8;
  T.inboxScr = 42.3; ev(T.inboxScr, 'pane');
  T.spot0 = W('v07', 'Nothing') + .1; T.spot1 = W('v07', 'silently') + 1.3;
  T.approveClick = W('v08', 'Approve') + .35; ev(T.approveClick + .05, 'pin'); ev(T.approveClick + .1, 'hit');
  cam(41.9, .5, [840, 520, 1.45], 'whip');
  cam(T.spot0 - .1, .7, [810, 510, 1.6], 'eio');
  cam(T.approveClick + .4, 1.2, [870, 530, 1.45], 'eio');
  CUR.show(T.approveClick - 1.1, T.approveClick + .55).move(T.approveClick - 1.1, T.approveClick - 1.1, pt(1100, 750)).move(T.approveClick - 1.05, T.approveClick - .04, at('approve', .5, .5), 26).click(T.approveClick);
  C.hide(41.9, T.inboxScr + .15)
   .jump(T.inboxScr + .15, T.inboxScr + .6, pt(900, 200), at('inboxrow', .08, 0), 40, { px: 6 })
   .stand(T.inboxScr + .6, T.approveClick - .7, at('inboxrow', .08, 0), { px: 6, eyes: 'd' })
   .jump(T.approveClick - .7, T.approveClick - .15, at('inboxrow', .08, 0), at('approve', .5, 0), 36, { px: 6 })
   .stand(T.approveClick - .15, 53.9, at('approve', .5, 0), { px: 6, eyes: t => t < T.approveClick + .55 ? 'wide' : 'happy', arms: t => t < T.approveClick - .15 + .9 ? 'down' : 'up' });

  // ═════ F. local promise, theme cycle, palette, graph finale (54.2–77.7)
  T.spotL0 = W('v08', 'local') + .05; T.spotL1 = W('v09', 'account') + .6;
  T.theme1 = beatCeil(W('v09', 'Just') + .3); ev(T.theme1, 'pop');
  T.theme2 = beatCeil(W('v09', 'finally') + .55); ev(T.theme2, 'pop');
  T.palette0 = 62.3; T.graphScr = 64.6; ev(T.palette0, 'pop');
  T.hopA = T.graphScr + 2.3; T.hopL = T.graphScr + 3.7; T.hopF2 = T.graphScr + 5.1; T.hover0 = T.graphScr + 5.3;
  T.out = 77.7; ev(T.out, 'whoosh', { d: 0 });
  T.cardT = W('v12', 'machine') + .1;
  cam(53.9, 1.4, [960, 540, 1.02], 'eio');
  cam(T.theme1 + 1, .8, [900, 300, 1.35], 'eio');            // push to the top bar for the theme stomp
  cam(T.palette0 - .3, .5, [820, 380, 1.4], 'eio');       // palette close-up
  cam(T.graphScr - .2, .9, [1080, 560, 1.28], 'eio');     // graph canvas
  cam(T.hopF2, 1.6, [1020, 520, 1.4], 'ss');              // settle on Field notes for the hover
  CUR.show(T.theme1 - .9, T.theme1 + .35).move(T.theme1 - .9, T.theme1 - .9, pt(1050, 420)).move(T.theme1 - .85, T.theme1 - .04, at('themebtn', .5, .5), 26).click(T.theme1)
    .show(T.theme2 - .9, T.theme2 + .35).move(T.theme2 - .9, T.theme2 - .9, pt(1050, 420)).move(T.theme2 - .85, T.theme2 - .04, at('themebtn', .5, .5), 26).click(T.theme2)
    .show(T.palette0 - .3, T.cardT - .7).move(T.palette0 - .3, T.palette0 - .3, pt(430, 145)).move(T.palette0 - .25, T.palette0 + .1, at('pal-graph', .5, .5), 16).click(T.palette0 + .12)
    .move(T.graphScr - .15, T.graphScr + .35, at('node-field', .5, .5), 40).click(T.graphScr + .2)
    .move(T.hopA - .5, T.hopA - .05, at('node-atlas', .5, .5), 30)
    .move(T.hopL - .5, T.hopL - .05, at('node-launch', .5, .5), 40)
    .move(T.hopF2 - .5, T.hopF2 - .05, at('node-field', .5, .5), 40);
  C.jump(53.9, 54.5, at('approve', .5, 0), at('wordmark', .5, 0), 170, { px: 7 })
   .stand(54.5, T.theme1 - .95, at('wordmark', .5, 0), { px: 7, eyes: t => t < W('v09', 'remembers') ? 'd' : 'happy', arms: t => t > W('v09', 'remembers') - .2 ? 'up' : 'down' })
   .jump(T.theme1 - .95, T.theme1 - .4, at('wordmark', .5, 0), at('themebtn', .5, 0), 70, { px: 6 })
   .stand(T.theme1 - .4, T.theme1 - .14, at('themebtn', .5, 0), { px: 6, eyes: 'd' })
   .jump(T.theme1 - .14, T.theme1, at('themebtn', .5, 0), at('themebtn', .5, 0), 26, { px: 6, big: true })
   .stand(T.theme1, T.theme2 - .14, at('themebtn', .5, 0), { px: 6, eyes: t => t < T.theme1 + 1 ? 'wide' : 'd' })
   .jump(T.theme2 - .14, T.theme2, at('themebtn', .5, 0), at('themebtn', .5, 0), 26, { px: 6, big: true })
   .stand(T.theme2, T.palette0 + .35, at('themebtn', .5, 0), { px: 6, eyes: 'happy', arms: 'up' })
   .jump(T.palette0 + .35, T.palette0 + .75, at('themebtn', .5, 0), at('pal-graph', .5, 0), 24, { px: 6 })
   .stand(T.palette0 + .75, T.graphScr + .05, at('pal-graph', .5, 0), { px: 6, eyes: t => t < T.graphScr ? 'd' : 'r' })
   .jump(T.graphScr + .05, T.graphScr + .5, at('pal-graph', .5, 0), at('node-field', .5, 0), 130, { px: 6 })
   .stand(T.graphScr + .5, T.hopA - .4, at('node-field', .5, 0), { px: 6, eyes: 'r' })
   .jump(T.hopA - .4, T.hopA, at('node-field', .5, 0), at('node-atlas', .5, 0), 44, { px: 6 })
   .stand(T.hopA, T.hopL - .4, at('node-atlas', .5, 0), { px: 6, eyes: 'd' })
   .jump(T.hopL - .4, T.hopL, at('node-atlas', .5, 0), at('node-launch', .5, 0), 54, { px: 6 })
   .stand(T.hopL, T.hopF2 - .4, at('node-launch', .5, 0), { px: 6, eyes: 'd' })
   .jump(T.hopF2 - .4, T.hopF2, at('node-launch', .5, 0), at('node-field', .5, 0), 44, { px: 6 })
   .stand(T.hopF2, T.cardT - .6, at('node-field', .5, 0), { px: 6, eyes: t => t < T.hover0 ? 'd' : 'happy', arms: t => t > T.hover0 ? 'up' : 'down' });

  // ═════ G. end card (77.7–86.0)
  C.jump(T.cardT - .6, T.cardT + .3, at('node-field', .5, 0), at('e-title', .5, 0, 0, 14), 170, { px: 9, big: true });
  C.stand(T.cardT + .3, 99, at('e-title', .5, 0, 0, 14), { px: 9, eyes: t => t < T.cardT + 1.2 ? 'happy' : 'shut', arms: 'down' });
  ev(T.cardT + 1.3, 'sleep');
  cam(T.cardT, DUR - T.cardT, [960, 565, 1.05], 'ss');
  CH.forEach(([t0]) => ev(t0, 'wipe'));
  ev(T.cardT + 1.2, 'final');
  T.fade = DUR - 1.1;
  return { C, C2, CUR };
}

const CH = [[17.4, '01', 'Write'], [25.8, '02', 'The agent remembers'], [33.4, '03', 'Taste, proposed'], [41.8, '04', 'You approve'], [61.4, '05', 'See the connections']];

export function frame(t) {
  const F = { t, hud: {}, fx: [], actors: [C, C2], cursor: CUR };
  F.cam = camAt(t);
  F.desk = {};
  const screen = t < T.tasteScr ? 'note' : t < T.inboxScr ? 'taste' : t < T.graphScr ? 'inbox' : 'graph';
  const A = F.app = { screen, inboxCount: 1, memInboxCount: t >= T.approveClick ? 1 : 2, winSt: {},
    themeName: t >= T.theme1 && t < T.theme2 ? 'Dark' : 'Light',
    palette: t >= T.palette0 && t < T.graphScr ? seg(t, T.palette0, T.palette0 + .3) : 0,
    graphHi: screen === 'graph' ? (t >= T.hopF2 ? 'field' : t >= T.hopL ? 'launch' : t >= T.hopA ? 'atlas' : 'field') : null };
  if (t < T.tasteScr) {
    const saving = t >= T.wr0 && t < T.saved;
    A.note = { typed: typed(TY.wr || [], 'Launch film: one loop — write, remember, approve.', t),
      caret: t >= T.click1 && t < T.correct && (t < TY.wr[0] || Math.floor(t * 2.4) % 2 === 0),
      corrected: t >= T.correct, saved: t >= T.saved ? 'saved' : saving ? 'saving' : 'idle',
      saveText: t >= T.saved ? 'Saved · vault/notes/field-notes.md' : saving ? 'Saving…' : 'Autosaves to vault' };
    A.memStage = t < T.mem0 ? 0 : t < T.memLand ? 1 : t < T.memSettle ? 2 : 3;
  }
  if (screen === 'taste') A.taste = { conf: confAt(t), evidence: t < T.conf0 + .6 ? 1 : t < T.conf0 + 1.2 ? 2 : 3, pinned: false };
  if (screen === 'inbox') A.inbox = { resolved: seg(t, T.approveClick, T.approveClick + .35) };
  if (t >= T.out) { const k = eio(seg(t, T.out, T.out + .9)); A.winSt = { op: 1 - k, tf: `scale(${1 - .1 * k}) translateY(${-40 * k}px)` }; }
  if (t >= T.out + .9) F.app = null;
  if (t >= T.out - .3) F.extra = endCard(t);
  if (t >= T.theme1 && t < T.theme1 + 1.2) F.theme = { dark: false, rev: { p: seg(t, T.theme1, T.theme1 + 1.2), toDark: true } };
  else if (t >= T.theme2 && t < T.theme2 + 1.2) F.theme = { dark: true, rev: { p: seg(t, T.theme2, T.theme2 + 1.2), toDark: false } };
  else F.theme = { dark: t >= T.theme1 && t < T.theme2, rev: null };
  hud(F, t);
  return F;
}

function endCard(t) {
  const k = seg(t, T.out + .2, T.out + .9), c = seg(t, T.cardT + .4, T.cardT + 1.1);
  return `<div class="end" style="top:238px"><span data-a="e-title" style="display:inline-block;font-family:News;font-size:128px;font-weight:460;letter-spacing:-.02em;color:var(--navy);opacity:${k};transform:translateY(${(1 - eo(k)) * 26}px)">Engram</span></div>
  <div class="end" style="top:402px;font-family:News;font-size:40px;font-style:italic;color:var(--ink2);opacity:${k}">One memory for you and your agents.</div>
  <div class="end" style="top:492px;opacity:${c}"><span class="termcard" data-a="termcard" style="display:inline-block;opacity:${c}"><span class="p">$</span> Download Engram_0.1.0_x64-setup.exe<br><span class="ok">~13 MB · Windows · macOS · Linux</span><br><span class="ok">→ your vault is set up for you</span></span></div>
  <div class="end" style="top:692px;font-size:23px;font-weight:500;color:var(--mute);opacity:${c}">Close the window and it lives in your tray — the server stays up for your agents.</div>`;
}

function hud(F, t) {
  const H = F.hud; H.dark = false;
  const s = SUBS.find(x => t >= x.t0 && t < x.t1);
  if (s) H.cap = { text: s.text, op: Math.min(seg(t, s.t0, s.t0 + .12), 1 - seg(t, s.t1 - .15, s.t1)), y: (1 - eo(seg(t, s.t0, s.t0 + .2))) * 10 };
  for (const [t0, no, nm] of CH) {
    if (t >= t0 && t < t0 + .85) H.wipe = { p: (t - t0) / .85, no, nm };
    if (t >= t0 + .6 && t < t0 + 7.6) H.chap = { no, nm, op: Math.min(seg(t, t0 + .6, t0 + .9), 1 - seg(t, t0 + 7.3, t0 + 7.6)) };
  }
  const KC = [[26.7, ['context()'], 'agent loads context', [26.95]], [T.mem0 - .1, ['MCP'], 'agent writes memory', [T.mem0]], [T.correct - .4, ['✎'], 'a correction', [T.correct]],
    [T.approveClick - .9, ['✓'], 'you approve', [T.approveClick]], [T.palette0 - .3, ['Ctrl', 'K'], 'command palette', [T.palette0 - .1]]];
  for (const [t0, keys, label, press] of KC) if (t >= t0 && t < t0 + 1.5) { const nxt = KC.find(k => k[0] > t0); if (nxt && t >= nxt[0]) continue;
    H.keys = { keys, label, op: Math.min(seg(t, t0, t0 + .15), 1 - seg(t, t0 + 1.25, t0 + 1.5)), dn: press.some(p => t >= p && t < p + .18), y: (1 - back(seg(t, t0, t0 + .3))) * 20 }; }
  if (t > T.spot0 - .1 && t < T.spot1 + .3) H.spot = { key: 'approve', op: Math.min(seg(t, T.spot0 - .1, T.spot0 + .3), 1 - seg(t, T.spot1, T.spot1 + .3)) };
  else if (t > T.spotL0 - .1 && t < T.spotL1 + .3) H.spot = { key: 'wordmark', op: Math.min(seg(t, T.spotL0 - .1, T.spotL0 + .3) * .85, 1 - seg(t, T.spotL1, T.spotL1 + .3)) };
  if (t > T.memLand + .05 && t < T.memLand + 1.9) H.toast = { key: 'mem-0', text: '✓ memory_write · saved to this note', op: Math.min(seg(t, T.memLand + .05, T.memLand + .25), 1 - seg(t, T.memLand + 1.6, T.memLand + 1.9)) };
  else if (t > T.approveClick + .1 && t < T.approveClick + 2.1) H.toast = { key: 'inboxrow', text: '✓ pinned to Taste · 0.83', op: Math.min(seg(t, T.approveClick + .1, T.approveClick + .3), 1 - seg(t, T.approveClick + 1.8, T.approveClick + 2.1)) };
  if (t > T.fade) H.fade = seg(t, T.fade, DUR);
}