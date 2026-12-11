// Pure 2D redraw of the Engram web app (three-pane notepad shell). Every label verified
// against the running app / docs/DESIGN.md: sidebar (Memory Inbox, Notes, Projects,
// Taste, Memory, Daily), context panel sections (Backlinks, Tags, Agent memory),
// Taste confidence rows, Memory Inbox approve flow. State -> HTML string, deterministic.
export const WIN = { x: 110, y: 74, w: 1700, h: 950 };

const st = (o = {}) => { let s = ''; if (o.op !== undefined && o.op < 1) s += `opacity:${Math.max(0, o.op).toFixed(3)};`;
  if (o.tf) s += `transform:${o.tf};`; if (o.blur) s += `filter:blur(${o.blur.toFixed(2)}px);`; return s; };

export function desk(D) { return `<div id="wall"></div>`; }

function sidebar(A) {
  const nav = [['Inbox', A.inboxCount ?? 1, false], ['Notes', '', A.screen === 'note'], ['Graph', '', A.screen === 'graph'],
    ['Taste', '', A.screen === 'taste'], ['Memory Inbox', A.memInboxCount ?? 2, A.screen === 'inbox'], ['Trash', '', false]];
  return `<div class="side">${nav.map(([n, c, on]) => `<div class="nav ${on ? 'on' : ''}">${n}${c !== '' ? `<span class="cnt ${A.screen === 'inbox' ? '' : 'hot'}">${c}</span>` : ''}</div>`).join('')}
    <div class="foot">v0.1 · local · no cloud</div></div>`;
}

function ctxPanel(A) {
  const mem = A.memStage || 0;
  let mems = `<div class="memrow"><div class="src">agent · observation</div>Engram stores notes as markdown in the vault.</div>`;
  if (mem === 0) mems += `<div class="memrow memlane" data-a="mem-0" style="opacity:0"><div class="src">agent · memory_write</div>The vault is the source of truth. Prefer plain markdown in project notes.</div>`;
  if (mem === 1) mems += `<div class="memrow pend memlane" data-a="mem-0"><div class="src">agent · writing…</div>memory_write(source_note: field-notes)</div>`;
  if (mem === 2) mems += `<div class="memrow hot memlane" data-a="mem-0"><div class="src">agent · memory_write · just now</div>The vault is the source of truth. Prefer plain markdown in project notes.</div>`;
  if (mem >= 3) mems += `<div class="memrow memlane" data-a="mem-0"><div class="src">agent · observation</div>The vault is the source of truth. Prefer plain markdown in project notes.</div>`;
  return `<div class="ctx" data-a="ctxpanel">
    <div class="csec"><h4>Backlinks (2)</h4><div class="row">Atlas brief</div><div class="row">Launch checklist</div></div>
    <div class="csec"><h4>Tags</h4><span class="chip">project/atlas</span><span class="chip">film</span></div>
    <div class="csec" data-a="memhead"><h4>Agent memory</h4>${mems}</div></div>`;
}

function notePage(A) {
  const N = A.note;
  const line = N.corrected
    ? `<span class="strike">Launch film: one loop — write, remember, approve.</span><br><span class="newtxt" data-a="caretline" data-pass="1">Launch film: plain, direct sentences. Checkable claims.${N.caret ? '<span class="caret"></span>' : ''}</span>`
    : `<span data-a="caretline" data-pass="1">${N.typed || ''}${N.caret ? '<span class="caret"></span>' : ''}</span>`;
  return `<div class="page">
    <div class="ntitle" data-a="title">Field notes: the launch film</div>
    <div class="tagrow"><span class="tag src">agent + human</span><span class="tag">project/atlas</span><span class="tag">film</span></div>
    <div class="prose" data-a="prose">
      <p>Atlas launch notes. Ship the film before the README rewrite, and keep every claim in it checkable against the running app. It links to <span class="wl">[[Atlas brief]]</span>.</p>
      <p data-a="editline">${line}</p>
      <p style="color:var(--mute)">Open questions stay open until the demo seed agrees with the vault. Nothing here is final until it is written down.</p>
    </div>
    <div class="nfoot"><span>312 words</span><span class="vaultline">vault/notes/field-notes.md</span><span>Backlinks 2</span><span class="save ${N.saved === 'saved' ? 'ok' : ''}" data-a="save">${N.saveText}</span></div>
  </div>`;
}

function tastePage(A) {
  const Tf = A.taste, pct = Math.round((Tf.conf || 0) * 100);
  return `<div class="page">
    <div class="pagehead">Taste</div>
    <div class="pagesub">Preferences your agent proposed from corrections. Engram scores them; you pin them.</div>
    <div class="trow" data-a="tasterow">
      <div class="rule">“Prefer plain, direct sentences.”</div>
      <div class="tmeta"><span>scope · project/atlas</span><span>evidence · <span data-a="evcount" data-pass="1">${Tf.evidence}</span></span><span class="badge ${Tf.pinned ? 'pin' : 'prop'}">${Tf.pinned ? 'Pinned' : 'Proposed'}</span></div>
      <div class="confwrap" style="display:flex;gap:14px;align-items:center"><div class="conf" data-a="confbar"><i style="width:${pct}%"></i></div><span class="confval" data-a="confval">${(Tf.conf || 0).toFixed(2)}</span><span style="font-size:12px;color:var(--mute)">confidence</span></div>
    </div>
    <div class="trow" style="opacity:.75"><div class="rule" style="font-size:15px">“Name the file before the contents, in launch notes.”</div><div class="tmeta"><span>scope · global</span><span>evidence · 4</span><span class="badge pin">Pinned</span></div></div>
  </div>`;
}

function inboxPage(A) {
  const I = A.inbox, done = (I.resolved || 0) > .45;
  return `<div class="page">
    <div class="pagehead">Memory Inbox</div>
    <div class="pagesub">Everything your agent wrote, waiting for your word. Nothing sticks silently.</div>
    <div class="tabrow"><span class="tab">Notes</span><span class="tab">Memories</span><span class="tab on">Taste</span><span class="tab">Episodes</span></div>
    <div class="irow" data-a="inboxrow" style="margin-top:84px;${done ? 'border-color:var(--addI);background:var(--add)' : ''}">
      <div class="rule">“Prefer plain, direct sentences.”</div>
      <div class="tmeta" style="margin-bottom:96px"><span class="badge prop">agent · taste_propose</span><span>from [[Field notes: the launch film]]</span><span class="confval">0.83</span></div>
      <div class="btnrow"><span class="btn approve ${done ? 'gone' : ''}" data-a="approve">${done ? 'Approved ✓' : 'Approve'}</span><span class="btn">Reject</span><span class="btn">Edit</span>${done ? '<span class="badge pin">Pinned · now in Taste</span>' : ''}</div>
    </div>
    <div class="irow" style="opacity:.8"><div class="rule" style="font-size:15px">“The demo seed lives in vault/Exports, not in notes.”</div><div class="tmeta"><span class="badge prop">agent · observation</span><span>memory · project/atlas</span></div></div>
  </div>`;
}

function graphPage(A) {
  const N = [['field', 500, 330, 16, 'Field notes: the launch film', 'notes/atlas/field-notes.md', 3, false],
    ['atlas', 295, 185, 11, 'Atlas brief', 'notes/atlas-brief.md', 2, false],
    ['launch', 705, 195, 11, 'Launch checklist', 'notes/launch-checklist.md', 2, false],
    ['reading', 760, 510, 5, 'Reading list', 'notes/reading-list.md', 0, true],
    ['weekly', 245, 525, 5, 'Weekly log', 'notes/weekly-log.md', 0, true]];
  const ED = [['field', 'atlas'], ['field', 'launch'], ['atlas', 'launch']];
  const hi = A.graphHi || null;
  const nbr = id => hi === null ? true : id === hi || ED.some(([a, b]) => (a === hi && b === id) || (b === hi && id === a));
  const pos = Object.fromEntries(N.map(n => [n[0], n]));
  const edges = ED.map(([a, b]) => { const on = hi !== null && (a === hi || b === hi);
    return `<line x1="${pos[a][1]}" y1="${pos[a][2]}" x2="${pos[b][1]}" y2="${pos[b][2]}" stroke="${on ? '#304B8E' : '#D8D5C0'}" stroke-width="${on ? 2.5 : 1.5}" opacity="${hi === null ? .55 : on ? .95 : .12}"/>`; }).join('');
  const nodes = N.map(n => { const [id, x, y, r, label, path, deg, orphan] = n; const dim = !nbr(id);
    return `<g opacity="${dim ? .18 : 1}"><circle data-a="node-${id}" cx="${x}" cy="${y}" r="${r}" stroke-width="1.5" stroke="${orphan ? '#D8D5C0' : '#F0EFE0'}" style="fill:${orphan ? '#FAF9EF' : id === hi ? '#304B8E' : '#4688BD'}"/><text x="${x}" y="${y - r - 7}" text-anchor="middle" font-size="13" style="fill:#304B8E;font-weight:600">${label}</text></g>`; }).join('');
  const tip = hi ? (() => { const n = N.find(n => n[0] === hi); return `<div class="gtip" data-a="gtip"><b>${n[4]}</b><span class="mono">${n[5]} · ${n[6]} ${n[6] === 1 ? 'link' : 'links'}${n[7] ? ' · orphan' : ''}</span></div>`; })() : '';
  return `<div class="page"><div class="pagehead">Graph</div>
    <div class="pagesub">5 notes · 3 links · drag to pan, scroll to zoom, click a note to open it.</div>
    <div class="graphwrap" data-a="graphwrap"><svg viewBox="0 0 1000 700" preserveAspectRatio="xMidYMid meet" style="width:100%;height:100%;display:block">${edges}${nodes}</svg>
    <div class="zoomctl"><span>+</span><span>−</span><span class="reset">Reset</span></div>${tip}</div></div>`;
}
function palette(A) {
  const p = A.palette || 0;
  return `<div class="palbg" style="opacity:${Math.min(1, p * 1.6)}"><div class="palpanel" style="transform:scale(${.96 + .04 * p})">
    <div class="palinput">Graph<span class="caret"></span><span class="mono">Ctrl K</span></div>
    <div class="palitem hl" data-a="pal-graph">Go to Graph<span class="hint">/graph</span></div>
    <div class="palitem">Go to Notes<span class="hint">/notes</span></div>
    <div class="palitem">Cycle theme<span class="hint">${A.themeName || 'Light'}</span></div>
  </div></div>`;
}
export function appWin(A, t) {
  const W = A.box || WIN;
  const main = A.screen === 'taste' ? tastePage(A) : A.screen === 'inbox' ? inboxPage(A) : A.screen === 'graph' ? graphPage(A) : notePage(A);
  return `<div class="win" data-a="win" style="left:${W.x}px;top:${W.y}px;width:${W.w}px;height:${W.h}px;${st(A.winSt || {})}">
    <div class="bbar"><div class="lights"><i></i><i></i><i></i></div><span class="wintitle">Engram</span><span class="winctl"><span>−</span><span>▢</span><span>✕</span></span></div>
    <div class="abar"><span class="wordmark" data-a="wordmark">Engram</span><span class="eyebrow">local memory</span>
      <span class="searchpill">⌕ Search or jump to…<span class="k"><span class="kbd">Ctrl</span><span class="kbd">K</span></span></span>
      <span class="themebtn" data-a="themebtn">${A.themeName || 'Light'}</span><span class="newbtn2">New note</span></div>
    <div class="shell">${sidebar(A)}<div class="main">${main}</div>${A.screen === 'note' ? ctxPanel(A) : ''}</div>${A.palette ? palette(A) : ''}</div>`;
}