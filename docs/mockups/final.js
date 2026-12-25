// Engine of the final mockup. Works with any number of sources. Nothing is saved: this is a drawing that reacts.
const S = { proj: 'marel', view: 'cols', lang: 'en', look: '', side: 1, panel: 0, lens: '', lsec: '', card: 0, only: 'all', off: {}, sheet: '', org: '', cm: '', at: '', cmp: '', menu: '', file: 0, zoom: 1, sel: '' };
const thin = s => s.replace(/ ([:;?!»])/g, '\u00a0$1').replace(/« /g, '«\u00a0'); // French spacing
const L = (en, fr) => S.lang === 'fr' ? thin(fr) : en, T = a => Array.isArray(a) ? L(a[0], a[1]) : a ?? '';
const esc = s => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const $ = (q, r = document) => r.querySelector(q), $$ = (q, r = document) => [...r.querySelectorAll(q)];
const own = Object.hasOwn, clone = o => JSON.parse(JSON.stringify(o ?? {})), same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const full = c => ({ dec: {}, park: {}, edit: {}, pos: {}, ...clone(c) });

/* ---------- state of each project and branch ---------- */
Object.values(PROJECTS).forEach(P => {
  const w = c => ({ now: full(c), base: full(c), taken: [], skip: {}, own: { ...P.own } });
  P.work = { [P.result.branch]: w(P.now), ...Object.fromEntries(Object.entries(P.others).map(([b, c]) => [b, w(c)])) };
  P.cur = P.result.branch; P.from = {}; P.lanes = ['main', ...P.srcs.map(s => s.branch), P.result.branch, ...Object.keys(P.others)];
  P.commits.forEach(c => c.c = full(c.c)); P.air = { id: P.sel, c: full(P.now) };
});
let P = PROJECTS.marel; S.sel = P.sel;
const W = () => P.work[P.cur], now = () => W().now, neg = () => P.kind === 'neg';
const X = id => P.blocks.find(x => x.id === id), src = id => P.srcs.find(s => s.id === id), ids = () => P.srcs.map(s => s.id);
const commit = id => P.commits.find(c => c.id === id), tip = b => P.commits.filter(c => c.br === b).at(-1) || commit(P.from[b]);
const name = k => k === 'b' ? T(P.base.name) : k === 'own' ? L('New wording', 'Nouveau texte') : T(src(k).name);
const hue = k => k === 'b' ? 'b' : k === 'own' ? 'own' : 's' + (ids().indexOf(k) + 1);
const mark = k => `<i class="mk ${hue(k)}" aria-hidden="true">${k === 'own' ? '' : name(k)[0]}</i>`, marks = a => `<span class="mks">${a.map(mark).join('')}</span>`;
const ancestors = id => { const s = new Set(), go = i => { if (!i || s.has(i)) return; s.add(i); commit(i)?.p.forEach(go); }; go(id); return s; };
const behind = () => { const a = ancestors(tip(P.cur).id); W().taken.forEach(t => a.add(t.id)); return a; };
const ahead = s => { const t = tip(src(s).branch); return behind().has(t.id) ? null : t; }; // the source has a commit this branch has not taken in

/* ---------- text of a block for one source, in one state ---------- */
const ver = (x, k, c = now()) => k === 'b' ? x.b : c.pos[k] && own(c.pos[k], x.id) ? c.pos[k][x.id] : x.v && own(x.v, k) ? x.v[k] : x.b;
const movers = (x, c) => ids().filter(k => ver(x, k, c) !== x.b);
const isPt = (x, c = now()) => !!x.what && (movers(x, c).length > 0 || own(c.dec, x.id));
const points = (c = now()) => P.blocks.filter(x => isPt(x, c));
const groups = (x, c = now()) => { const g = [{ k: 'b', by: ['b'], txt: x.b }]; movers(x, c).forEach(k => { const t = ver(x, k, c), e = g.find(o => o.txt === t && o.k !== 'b'); e ? e.by.push(k) : g.push({ k, by: [k], txt: t }); }); return g; };
const status = (x, c = now()) => { const d = c.dec[x.id]; return d ? d.ok ? 'ok' : 'prop' : own(c.park, x.id) ? 'park' : 'open'; };
const settled = (x, c = now()) => status(x, c) === 'ok';
const ST = { ok: () => neg() ? L('Provisionally agreed', 'Accord provisoire') : L('Approved', 'Approuvé'), prop: () => L('Proposed', 'Proposé'), park: () => L('Parked', 'Réservé'), open: () => L('Open', 'Ouvert') };
const stTag = (x, c) => `<span class="st ${status(x, c)}">${ST[status(x, c)]()}</span>`;
const left = c => points(c).filter(x => !settled(x, c)).length;
const res = (x, c = now()) => { const d = c.dec[x.id]; return d ? d.txt : own(c.edit, x.id) ? c.edit[x.id] : x.b; };
// The words kept in a decision came from a source that has since asked for something else.
const newer = x => { const d = now().dec[x.id]; return d && src(d.k) && ver(x, d.k) !== d.txt && !same(d.ack, ver(x, d.k)) ? d.k : ''; };
const order = (c = now(), k = '') => { const o = P.secs.map(s => s.id), m = P.blocks.find(x => x.move); if (m && (k ? ver(m, k, c) : res(m, c)) === 'go') { o.splice(o.indexOf(m.sec), 1); o.splice(o.indexOf(m.move) + 1, 0, m.sec); } return o; };
const sec = id => P.secs.find(s => s.id === id), art = (id, c) => order(c).indexOf(id) + 1, head = (id, c) => (neg() ? 'Article ' : '') + art(id, c) + '. ' + sec(id).t;

/* ---------- word comparison ---------- */
// Punctuation is a token of its own, so a comma never marks the word before it as changed.
const cut = s => s ? s.replace(/([.,;:])(?=\s|$)/g, ' $1').trim().split(/\s+/) : [];
const glue = w => w.join(' ').replace(/(\S) ([.,;:])(?=\s|$)/g, '$1$2');
function diff(a, b) {
  if (a === b) return a == null ? [] : [['=', cut(a)]];
  const p = cut(a), q = cut(b), n = p.length, m = q.length, g = Array.from({ length: n + 1 }, () => Array(m + 1).fill(0)), o = [];
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) g[i][j] = p[i] === q[j] ? g[i + 1][j + 1] + 1 : Math.max(g[i + 1][j], g[i][j + 1]);
  const put = (k, w) => { const l = o.at(-1); l && l[0] === k ? l[1].push(w) : o.push([k, [w]]); };
  let i = 0, j = 0; while (i < n || j < m) if (i < n && j < m && p[i] === q[j]) { put('=', p[i++]); j++; } else if (i < n && (j >= m || g[i + 1][j] >= g[i][j + 1])) put('-', p[i++]); else put('+', q[j++]);
  return o;
}
const run = a => a.filter(Boolean).join(' ').replace(/ ([.,;:])(?=\s|$|<)/g, '$1').replace(/ (<ins[^>]*>)(?=[.,;:](?:\s|<))/g, '$1');
const mix = (a, b, k, dels = true) => run(diff(a, b).map(([o, w]) => o === '=' ? esc(w.join(' ')) : o === '+' ? `<ins class="${hue(k)}">${esc(glue(w))}</ins>` : dels ? `<del>${esc(glue(w))}</del>` : ''));
// Line up every version on the words of the base. Changes that touch are grouped, never paired by order of appearance.
function align(base, vs) {
  const p = cut(base), ed = {}, iv = [], out = [], g = [];
  Object.entries(vs).forEach(([v, t]) => { let i = 0, last; ed[v] = []; if ((t ?? '') !== (base ?? '')) diff(base || null, t || null).forEach(([k, w]) => { if (k === '=') { i += w.length; last = 0; return; } if (!last) { last = { s: i, e: i, w: [] }; ed[v].push(last); iv.push(last); } if (k === '-') { i += w.length; last.e = i; } else last.w.push(...w); }); });
  iv.sort((a, b) => a.s - b.s || a.e - b.e).forEach(e => { const l = g.at(-1); l && e.s <= l[1] ? l[1] = Math.max(l[1], e.e) : g.push([e.s, e.e]); });
  let i = 0; g.forEach(([a, z]) => { if (a > i) out.push(glue(p.slice(i, a))); const o = { b: glue(p.slice(a, z)) }; Object.keys(vs).forEach(v => { let j = a; const w = []; ed[v].filter(e => e.s >= a && e.e <= z).forEach(e => { w.push(...p.slice(j, e.s), ...e.w); j = e.e; }); o[v] = glue([...w, ...p.slice(j, z)]); }); out.push(o); i = z; });
  if (i < p.length) out.push(glue(p.slice(i))); return out;
}
const vsOf = (x, c) => Object.fromEntries(movers(x, c).map(k => [k, ver(x, k, c)]));
const br = w => `<span class="br">[${esc(w) || '–'}]</span>`;
const over = (x, vs, f) => run(align(x.b, vs).map(o => typeof o === 'string' ? esc(o) : f(o)));
// Each of these returns a list of paragraphs. An empty list means there is no text here.
function brackets(x, c = now()) {
  const d = c.dec[x.id], r = res(x, c);
  if (x.move) return [d ? esc(T(x.lab[r])) : `${br(T(x.lab.stay))} ${br(T(x.lab.go))}`];
  if (x.multi) return d ? d.txt.map(t => d.ok ? esc(t) : br(t)) : groups(x, c).slice(1).map(o => br(o.txt));
  if (settled(x, c) || !isPt(x, c)) return r == null ? [] : [esc(r)];
  if (d) return [r === x.b ? over(x, vsOf(x, c), o => br(o.b)) : over(x, { m: r }, o => br(o.m))];
  return [over(x, vsOf(x, c), o => [...new Set([o.b, ...movers(x, c).map(k => o[k])])].filter(w => w || o.b).map(br).join(' '))];
}
function tracked(x, c = now()) {
  const d = c.dec[x.id], r = res(x, c);
  if (x.multi) return (d ? d.k.map((k, i) => [k, d.txt[i]]) : movers(x, c).map(k => [k, ver(x, k, c)])).map(([k, t]) => settled(x, c) ? esc(t) : `<ins class="${hue(k)}">${esc(t)}</ins>`);
  if (!isPt(x, c)) return r == null ? [] : [own(c.edit, x.id) ? mix(x.b, r, 'own') : esc(r)];
  if (d) return settled(x, c) ? r == null ? [] : [esc(r)] : [mix(x.b, r, d.k) || esc(x.b)];
  return [over(x, vsOf(x, c), o => { const seen = new Set([o.b]); return run([o.b && `<del>${esc(o.b)}</del>`, ...movers(x, c).map(k => seen.has(o[k]) || !o[k] ? '' : (seen.add(o[k]), `<ins class="${hue(k)}">${esc(o[k])}</ins>`))]); })];
}
const mine = (x, k, c = now(), dels = true) => { const t = ver(x, k, c); return x.move ? esc(T(x.lab[t])) : t == null ? (x.b && dels ? `<del>${esc(x.b)}</del>` : '') : mix(x.b, t, k, dels); };
const plain = h => h.replace(/<[^>]*>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');
// The few words that change, for buttons and tracks.
function bit(x, t) {
  if (x.move) return T(x.lab[t]); if (Array.isArray(t)) return L(`${t.length} kept`, `${t.length} gardée${t.length > 1 ? 's' : ''}`);
  if (t == null) return x.b == null ? L('Leave out', 'Ne pas ajouter') : L('Delete it', 'La supprimer'); if (x.b == null) return t;
  const other = t === x.b ? groups(x)[1]?.txt : x.b; if (other == null) return L('Keep it', 'La conserver');
  const d = diff(other, t).filter(e => e[0] === '+').map(e => glue(e[1]).replace(/^[.,;:] /, '')).join(' … ');
  return !d ? L('Without it', 'Sans cet ajout') : /^[\d,.]+$/.test(d) ? d + T(x.unit) : d;
}

/* ---------- small parts ---------- */
const IC = { branch: '<circle cx="5" cy="4" r="2"/><circle cx="5" cy="14" r="2"/><circle cx="13" cy="6" r="2"/><path d="M5 6v6M13 8c0 3-8 1-8 4"/>', commit: '<circle cx="9" cy="9" r="3.2"/><path d="M1.5 9h4.3M12.2 9h4.3"/>', tag: '<path d="M2.5 9V3h6l7 7-6 6z"/><circle cx="6" cy="6.5" r=".8"/>', write: '<path d="M3 15l.8-3.5L12.500 2.800l2.700 2.700L6.500 14.200z"/>', track: '<path d="M3 4h12M3 9h5M11 9h4M3 14h9"/><path d="M7 9h5" stroke-width="2.6"/>', cols: '<rect x="2" y="3" width="14" height="12" rx="2"/><path d="M6.7 3v12M11.300 3v12"/>', tracks: '<path d="M2 4h6M10 4h6M2 9h3M7 9h9M2 14h9"/>', lens: '<circle cx="8" cy="8" r="5"/><path d="M12 12l4 4"/>', room: '<rect x="2" y="3" width="14" height="9.5" rx="1.5"/><path d="M9 12.500V16M6 16h6"/>', history: '<circle cx="9" cy="9" r="6.5"/><path d="M9 5v4l3 2"/>', park: '<path d="M6 4v10M12 4v10"/>', prev: '<path d="M11 4L6 9l5 5"/>', next: '<path d="M7 4l5 5-5 5"/>', up: '<path d="M4 11l5-5 5 5"/>', down: '<path d="M4 7l5 5 5-5"/>', check: '<path d="M3.5 9.5l3.5 4 7.5-9"/>', page: '<path d="M4 2h7l3 3v11H4z"/>', side: '<rect x="2" y="3" width="14" height="12" rx="2.5"/><path d="M7 3v12"/>', panel: '<rect x="2" y="3" width="14" height="12" rx="2.5"/><path d="M11.5 3v12"/>', into: '<path d="M9 2v9M5.500 7.500L9 11l3.500-3.500M3 12v3h12v-3"/>', x: '<path d="M5 5l8 8M13 5l-8 8"/>' };
const ic = k => `<svg class="ic" viewBox="0 0 18 18" aria-hidden="true">${IC[k]}</svg>`;
const btn = (a, h, c = '', x = '') => `<button type="button" data-a="${a}" class="${c}" ${x}>${h}</button>`;
const icon = (a, i, n, c = 'round') => btn(a, ic(i), c, `aria-label="${n}" title="${n}"`);
const lights = '<span class="lights" aria-hidden="true"><i></i><i></i><i></i></span>';
const pts = n => L(`${n} open ${n === 1 ? 'point' : 'points'}`, `${n} point${n > 1 ? 's' : ''} ouvert${n > 1 ? 's' : ''}`);
const VIEWS = () => [['write', L('Write', 'Rédiger')], ['track', L('Changes', 'Suivi')], ['cols', L('Columns', 'Colonnes')], ['tracks', L('Tracks', 'Pistes')], ['room', L('Room screen', 'Écran de salle')], ['history', L('History', 'Historique')]];
const viewSeg = () => { const one = ([v, n], i) => btn('view:' + v, ic(v) + (i < 4 ? n : ''), '', `aria-pressed="${S.view === v}" ${i > 3 ? `aria-label="${n}" title="${n}"` : ''}`), v = VIEWS(); return `<div class="segs"><div class="seg glass" role="group" aria-label="${L('View', 'Vue')}">${v.slice(0, 4).map(one).join('')}</div><div class="seg glass" role="group" aria-label="${L('Room and history', 'Salle et historique')}">${v.slice(4).map((x, i) => one(x, i + 4)).join('')}</div></div>`; };
const lensBtn = () => S.view === 'write' && !S.at && !S.cmp ? `<div class="seg glass">${btn('lens:', ic('lens') + L('Lens', 'Loupe'), '', `aria-pressed="${!!S.lens}"`)}</div>` : '';

/* ---------- what is not committed yet ---------- */
const KEYS = ['dec', 'park', 'edit'];
const pend = () => { const w = W(); return [...w.taken.map(t => 't-' + t.src), ...P.blocks.filter(x => KEYS.some(f => !same(w.now[f][x.id], w.base[f][x.id]))).map(x => x.id)]; };
const candidate = () => { const w = W(), h = clone(w.base); pend().filter(i => !w.skip[i]).forEach(i => { if (i.startsWith('t-')) { const k = i.slice(2); h.pos[k] = clone(w.now.pos[k]); } else KEYS.forEach(f => own(w.now[f], i) ? h[f][i] = clone(w.now[f])[i] : delete h[f][i]); }); return h; };
const told = i => {
  if (i.startsWith('t-')) { const t = W().taken.find(t => t.src === i.slice(2)); return [L(`New text from ${name(t.src)}`, `Nouveau texte : ${name(t.src)}`), t.ids.map(id => T(X(id).what)).join(', ')]; }
  const x = X(i), d = now().dec[i]; if (!x.what) return [L('Edited: ', 'Modifié : ') + head(x.sec), esc(res(x))];
  return [T(x.what), d ? `${ST[status(x)]()}: ${esc(bit(x, d.txt))}${d.why ? '. ' + esc(d.why) : ''}` : own(now().park, i) ? `${ST.park()}. ${esc(now().park[i])}` : L('Open again', 'De nouveau ouvert')];
};
const state = () => pend().length ? L(`${pend().length} not committed`, `${pend().length} sans commit`) : L('Saved, all committed', 'Enregistré, tout est validé');

/* ---------- settling a point ---------- */
const acts = x => { const s = status(x); return `<span class="acts" data-acts="${x.id}">${s === 'ok' ? btn('reopen:' + x.id, L('Reopen', 'Rouvrir'), 'plain') : s === 'prop' ? btn('note:agree:' + x.id, ic('check') + (neg() ? L('Record agreement', 'Acter l’accord') : L('Approve', 'Approuver')), 'plain go2') : btn(s === 'park' ? 'unpark:' + x.id : 'note:park:' + x.id, s === 'park' ? L('Reopen', 'Rouvrir') : ic('park') + L('Park', 'Réserver'), 'plain')}${btn('origin:' + x.id, ic('history') + L('Origin', 'Origine'), 'plain')}</span>`; };
const why = x => { const d = now().dec[x.id], w = d ? d.why : now().park[x.id]; return w ? `<small>${status(x) === 'park' ? L('Waiting for: ', 'En attente de : ') : ''}${esc(w)}</small>` : ''; };
const newerBox = x => { const k = newer(x); return k ? `<div class="newer">${L(`${name(k)} now asks for`, `${name(k)}, nouvelle demande :`)} <b>${esc(bit(x, ver(x, k)))}</b>. ${L('The text you settled on has not changed.', 'Le texte retenu n’a pas changé.')}<div class="acts">${btn('keep:' + x.id, L('Keep it', 'Le garder'), 'plain')}${btn('renew:' + x.id, L('Reopen', 'Rouvrir'), 'plain')}</div></div>` : ''; };
const chosen = (x, o) => { const d = now().dec[x.id]; return !!d && (x.multi ? o.k !== 'b' && d.k.includes(o.k) : d.k !== 'own' && same(d.txt, o.txt)); };
const opts = x => `<div class="opts" role="group" aria-label="${T(x.what)}">${groups(x).filter(o => !x.multi || o.k !== 'b').map(o => btn(`pick:${x.id}:${o.k}`, marks(o.by) + `<span><small>${o.by.map(name).join(', ')}</small><b>${esc(bit(x, o.txt))}</b></span>${chosen(x, o) ? `<span class="ck">${x.multi ? now().dec[x.id].k.indexOf(o.k) + 1 : ic('check')}</span>` : ''}`, hue(o.by[0]), `aria-pressed="${chosen(x, o)}"`)).join('')}</div>${x.multi ? `<p style="margin-bottom:9px"><small>${L('You can keep several. The numbers give their order.', 'Vous pouvez en garder plusieurs. Les numéros donnent l’ordre.')}</small></p>` : ''}`;
const field = x => x.move || x.multi ? '' : `<textarea data-own="${x.id}" aria-label="${L('Write another wording', 'Rédiger un autre texte')}" placeholder="${L('Write another wording', 'Rédiger un autre texte')}">${esc(now().dec[x.id]?.k === 'own' ? res(x) : '')}</textarea>`;
const suggest = x => W().own[x.id] && !now().dec[x.id] ? `<p style="margin:-3px 0 9px">${btn('draft:' + x.id, L('Use my draft: ', 'Reprendre mon brouillon : ') + esc(bit(x, W().own[x.id])), 'lnk go2')}</p>` : '';
const card = (x, nav = 1) => `<div class="card"><div class="top">${stTag(x)}${nav ? icon('step:-1', 'prev', L('Previous point', 'Point précédent')) + icon('step:1', 'next', L('Next point', 'Point suivant')) : ''}</div><h3>${T(x.what)}</h3>${newerBox(x)}${opts(x)}${field(x)}${suggest(x)}${acts(x)}<div class="why">${why(x)}${x.note ? `<p>${ic('page')} ${L('Private note: ', 'Note privée : ')}${T(x.note)}</p>` : ''}</div></div>`;

/* ---------- the page ---------- */
const link = (x, h) => `<span class="pt ${S.sel === x.id && (S.card || S.view === 'track') ? 'on' : ''}" data-a="open:${x.id}" role="button" tabindex="0" ${S.sel === x.id ? 'data-cur' : ''}>${h}</span>`;
function section(id, f, c, ghost = '') {
  const s = sec(id), rows = P.blocks.filter(x => x.sec === id && !x.move).map(x => [x, f(x)]).filter(r => r[1].length || ghost), body = rows.map(([x, h]) => { const g = h.length ? h : [`<span class="ghost">${ghost}</span>`]; return x.row ? `<tr data-b="${x.id}"><td>${x.row}</td><td>${g.join('')}</td></tr>` : `<div data-b="${x.id}">${g.map(t => `<p>${t}</p>`).join('')}</div>`; }).join('');
  return `<h2>${head(id, c)}</h2>${s.head ? `<table><tr><th>${s.head[0]}</th><th>${s.head[1]}</th></tr>${body}</table>` : body}`;
}
function doc(f, { c = now(), k = '', moves = false } = {}) {
  const m = P.blocks.find(x => x.move), hint = moves && m && !c.dec[m.id], by = hint && movers(m, c)[0];
  return `<h1>${P.title}</h1>` + order(c, k).map(id => { let h = section(id, f, c); if (hint && by && id === m.sec) h = h.replace('</h2>', ` ${link(m, `<ins class="${hue(by)} mv">${L(`${name(by)} moves this`, `Déplacé : ${name(by)}`)}</ins>`)}</h2>`); if (hint && by && id === m.move) h += `<div class="land ${hue(by)}">${L(`${name(by)} would place “${sec(m.sec).t}” here`, `Place demandée pour « ${sec(m.sec).t} » : ${name(by)}`)}</div>`; return `<section data-s="${id}">${h}</section>`; }).join('');
}
const live = () => doc(x => { const h = brackets(x); return isPt(x) && !settled(x) ? h.map(t => link(x, t)) : x.multi ? h : h.map(t => `<span class="ty" contenteditable="true" spellcheck="false" role="textbox" aria-label="${head(x.sec)}" data-ed="${x.id}">${t}</span>`); });
const textAt = (x, c) => c.none ? (x.b == null || x.move ? [] : [x.b]) : c.src ? (ver(x, c.src, c.c) == null ? [] : [ver(x, c.src, c.c)]) : brackets(x, c.c).map(plain);
const delta = (x, a, b) => a.length < 2 && b.length < 2 ? [mix(a[0] ?? null, b[0] ?? null, 'own')] : [...a.filter(t => !b.includes(t)).map(t => `<del>${esc(t)}</del>`), ...b.map(t => a.includes(t) ? esc(t) : `<ins class="own">${esc(t)}</ins>`)];
function writeView() {
  const id = S.at || S.cmp, c = id && commit(id);
  const banner = id ? `<div class="banner">${ic(S.at ? 'history' : 'track')}<span><b>${esc(c.m)}</b>, ${T(c.d)}. ${S.at ? L('Read only.', 'Lecture seule.') : L('Changes from this commit to the text today.', 'Changements entre ce commit et le texte actuel.')}</span>${S.at ? btn('cmp:' + id, L('Compare with today', 'Comparer avec aujourd’hui'), 'plain') : ''}${btn('sheet:branch', L('New branch from here', 'Nouvelle branche d’ici'), 'plain')}${btn('today:', L('Back to today', 'Revenir à aujourd’hui'), 'plain')}</div>` : '';
  const k = c?.src || '', body = S.at ? doc(x => c.src ? [mine(x, k, c.c)].filter(Boolean) : textAt(x, c).map(t => esc(t)), { c: c.none ? full() : c.c, k }) : S.cmp ? doc(x => { const a = textAt(x, c), b = brackets(x).map(plain); return a.length + b.length ? delta(x, a, b) : []; }) : live();
  return banner + `<div class="pg ${S.panel ? 'two' : ''} ${S.lens ? 'lensing' : ''}"><div class="sheetw"><div class="paper"><article class="doc" aria-label="${P.title}">${body}</article>${S.lens && !id ? lens() : ''}</div></div>${S.panel ? session() : ''}</div>${S.card && !id && !S.lens ? `<div class="float glass" id="float">${card(X(S.sel))}</div>` : ''}`;
}
// The lens shows one whole article as another source wrote it, in place.
const lens = () => `<div class="lz" id="lz"><div class="pick" role="group" aria-label="${L('Version in the lens', 'Version dans la loupe')}">${['b', ...ids()].map(k => btn('through:' + k, mark(k) + (S.lens === k || P.srcs.length < 3 ? name(k) : ''), '', `aria-pressed="${S.lens === k}" title="${name(k)}" aria-label="${name(k)}"`)).join('')}<span class="end">${icon('lmove:-1', 'up', L('Previous article', 'Article précédent'))}${icon('lmove:1', 'down', L('Next article', 'Article suivant'))}${icon('lens:', 'x', L('Close the lens', 'Fermer la loupe'))}</span></div><div class="doc" aria-live="polite"><section>${section(S.lsec, x => { const h = mine(x, S.lens, now(), false); return x.multi && x.b == null && !h ? [] : h ? [h] : []; }, now(), L('No text here', 'Aucun texte ici'))}</section></div></div>`;
const session = () => { const p = pend(); return `<aside class="panel"><h3>${L('Not committed', 'Sans commit')}</h3>${p.map(i => { const [a, b] = told(i); return btn(i.startsWith('t-') ? 'idle:' : 'sel:' + i, `<b>${a}</b><small>${b}</small>`, 'li'); }).join('') || `<p>${L('Your changes are listed here until you commit them.', 'Vos changements restent ici jusqu’au commit.')}</p>`}<h3>${L('Not settled', 'À régler')}</h3>${points().filter(x => !settled(x)).map(x => btn('open:' + x.id, `<b>${T(x.what)}</b><small>${head(x.sec)}. ${ST[status(x)]()}</small>`, 'li', S.sel === x.id ? 'aria-current="true"' : '')).join('') || `<p>${L('Nothing left to settle.', 'Plus rien à régler.')}</p>`}</aside>`; };
function trackView() {
  const body = `<div class="paper"><article class="doc">${doc(x => tracked(x).map(h => isPt(x) ? link(x, h) : h), { moves: true })}</article></div>`;
  if (!S.side) return `<div class="pg">${body}</div><div class="float glass" id="float">${card(X(S.sel))}</div>`;
  return `<div class="pg two">${body}<div class="margin">${points().map(x => `<div class="nt ${S.sel === x.id ? 'on' : ''}" data-nt="${x.id}">${S.sel === x.id ? card(x) : btn('sel:' + x.id, `<b>${T(x.what)}</b><span class="l">${marks(movers(x))}${stTag(x)}</span>${newer(x) ? `<small>${L('A newer text has arrived', 'Un texte plus récent est arrivé')}</small>` : ''}`)}</div>`).join('')}</div><svg class="lead" aria-hidden="true"></svg></div>`;
}

/* ---------- columns ---------- */
function cols() {
  const on = k => !S.off[k], shown = ['b', ...ids()].filter(on), keep = x => S.only === 'all' || (isPt(x) && (S.only === 'open' ? !settled(x) : Object.keys(x.was || {}).length > 0));
  const no = Object.fromEntries(P.blocks.filter(x => !x.move).map((x, i) => [x.id, i + 1]));
  const cell = (x, k) => { const t = ver(x, k), was = x.was?.[k] ? `<span class="was">${L('before: ', 'avant : ')}${x.was[k]}</span>` : ''; if (k !== 'b' && t === x.b) return `<td class="same">${L(`Same as ${name('b').toLowerCase()}`, `Identique : ${name('b').toLowerCase()}`)}${was}</td>`;
    const pick = S.sel === x.id && isPt(x) && !(k === 'b' && x.multi), g = pick && groups(x).find(o => o.by.includes(k)), got = isPt(x) && now().dec[x.id] && groups(x).some(o => o.by.includes(k) && chosen(x, o));
    return `<td class="${got ? 'got ' + hue(k) : ''}">${k === 'b' ? t == null ? `<span class="same">${L('No text', 'Aucun texte')}</span>` : x.move ? T(x.lab[t]) : esc(t) : mine(x, k)}${was}${pick ? `<div>${btn(`pick:${x.id}:${g.k}`, (chosen(x, g) ? ic('check') : '') + (chosen(x, g) ? L('Used', 'Repris') : x.multi ? L('Keep this too', 'Garder aussi') : L('Use this', 'Reprendre')), 'plain use', `aria-pressed="${chosen(x, g)}"`)}</div>` : ''}</td>`; };
  const last = x => !isPt(x) ? own(now().edit, x.id) ? mix(x.b, res(x), 'own') : x.b == null ? `<span class="same">${L('No text', 'Aucun texte')}</span>` : `<span class="same">${L('Unchanged', 'Inchangé')}</span>` : `<div data-res="${x.id}">${resCell(x)}</div>${S.sel === x.id ? newerBox(x) + (settled(x) ? '' : field(x) + suggest(x)) + acts(x) : ''}`;
  const rows = order().map(s => { const r = P.blocks.filter(x => x.sec === s && keep(x)); return r.length ? `<tr class="art"><td colspan="${shown.length + 2}"><span>${head(s)}</span></td></tr>` + r.map(x => `<tr ${isPt(x) ? `data-a="sel:${x.id}" class="${S.sel === x.id ? 'on' : ''}" ${S.sel === x.id ? 'data-cur' : ''}` : ''}><td class="n">${x.move ? '↕' : no[x.id]}</td>${shown.map(k => cell(x, k)).join('')}<td class="res">${last(x)}</td></tr>`).join('') : ''; }).join('');
  const hd = k => { const c = k === 'b' ? P.commits[0] : commitTaken(k); return `<th><div>${mark(k)}${name(k)}</div><small>${esc(c.tag || c.id)}, ${T(c.d)}</small></th>`; };
  return `<div class="colw"><div class="tools"><span class="pair">${[['all', L('Every clause', 'Tout le texte')], ['open', L('Not settled', 'À régler')], ['moved', L('Moved since last time', 'A changé depuis la dernière fois')]].map(([v, n]) => btn('only:' + v, n, '', `aria-pressed="${S.only === v}"`)).join('')}</span><span class="end">${['b', ...ids()].map(k => btn('off:' + k, mark(k) + name(k), 'chip', `aria-pressed="${on(k)}"`)).join('')}</span></div>
    ${arrivals()}<div class="grid" data-scroll><table class="four" ${shown.length > 4 ? 'style="--cw:186px"' : ''}><thead><tr><th class="n"><span class="same">#</span></th>${shown.map(hd).join('')}<th class="res"><div>${mark('own')}${T(P.result.name)}</div><small data-left>${pts(left())}</small></th></tr></thead><tbody>${rows}</tbody></table></div></div>`;
}
const resCell = x => (x.row ? x.row + ': ' : '') + (brackets(x).map(t => x.multi ? `<p>${t}</p>` : t).join('') || `<span class="same">${L('Deleted', 'Supprimé')}</span>`) + `<br>${stTag(x)}${why(x)}`;
const commitTaken = k => { const a = behind(); return P.commits.filter(c => c.br === src(k).branch && a.has(c.id)).at(-1) || P.commits[0]; };
const arrivals = () => P.cur !== P.result.branch ? '' : ids().filter(ahead).map(k => { const c = ahead(k), n = P.blocks.filter(x => ver(x, k) !== ver(x, k, c.c)).length; return `<div class="banner" style="max-width:none;width:100%;margin-bottom:10px">${mark(k)}<span><b>${esc(c.m)}</b> ${L(`is on ${src(k).branch}. The ${T(P.result.name).toLowerCase()} does not use it yet.`, `est sur ${src(k).branch}. ${T(P.result.name)} : pas encore intégré.`)}</span>${btn('at:' + c.id, L('Read it', 'Lire'), 'plain')}${btn('take:' + k, L(`Take in ${n} ${n === 1 ? 'change' : 'changes'}`, `Intégrer ${n} changement${n > 1 ? 's' : ''}`), 'plain go2')}</div>`; }).join('');

/* ---------- tracks ---------- */
const len = x => Math.max(...[x.b, ...ids().map(k => ver(x, k))].map(t => (t || '').split(' ').length), x.row ? 7 : 0, 6) + 1;
function place() { const p = {}, s = {}; let u = 0; order().forEach(k => { const a = u; P.blocks.filter(x => x.sec === k && !x.move && (x.b != null || isPt(x))).forEach(x => { p[x.id] = [u, len(x)]; u += len(x); }); s[k] = [a, u - a]; u += 1.6; }); const pc = o => Object.keys(o).forEach(k => o[k] = o[k].map(n => n / u * 100)); pc(p); pc(s); return { p, s }; }
function tracks() {
  const { p, s } = place(), at = ([a, w], g = .12) => `left:${a + g}%;width:${w - g * 2}%`, x = X(S.sel), secs = Object.keys(s), base = secs.map(k => `<span class="sg" style="${at(s[k])}"></span>`).join(''), list = points().filter(y => !y.move), mvp = P.blocks.find(y => y.move);
  const tag = (y, t) => t == null ? '−' : y.b == null ? '+ ' + t : bit(y, t), clip = (y, k, t, c) => btn('sel:' + y.id, esc(tag(y, t)), `clip ${hue(k)} ${c} ${S.sel === y.id ? 'on' : ''}`, `style="${at(p[y.id])}" title="${T(y.what)}: ${esc(tag(y, t))}"`);
  const lane = k => base + list.filter(y => ver(y, k) !== y.b).map(y => clip(y, k, ver(y, k), now().dec[y.id] && !groups(y).some(o => o.by.includes(k) && chosen(y, o)) ? 'lost' : '')).join('') + (mvp && !now().dec[mvp.id] && ver(mvp, k) === 'go' ? `<svg class="arc ${hue(k)}" data-from="${s[mvp.sec][0] + s[mvp.sec][1] / 2}" data-to="${s[mvp.move][0] + s[mvp.move][1]}" aria-hidden="true"></svg>` : '');
  const fin = base + list.map(y => { const d = now().dec[y.id], st = status(y); return d ? clip(y, x_k(d), d.txt, d.ok ? '' : 'pr') : btn('sel:' + y.id, ST[st](), `clip ${st === 'park' ? 'pk' : 'op'} ${S.sel === y.id ? 'on' : ''}`, `style="${at(p[y.id])}" title="${T(y.what)}, ${ST[st]()}"`); }).join('');
  const here = x.move ? s[x.sec] : p[x.id];
  return `<div class="trk"><div class="upper"><div data-scroll>${score(x)}</div><aside data-scroll>${card(x)}</aside></div><div class="tl"><div class="hd"><b>${L('Whole text', 'Texte entier')}</b><small>${pts(left())}</small><span class="key"><small>${L('Solid: settled', 'Plein : réglé')}</small><small>${L('Outlined: proposed', 'Contour : proposé')}</small><small>${L('Dashed: open', 'Pointillé : ouvert')}</small></span><span class="pair">${[[1, L('Fit', 'Tout')], [2.5, L('Zoom in', 'Agrandir')]].map(([z, n]) => btn('zoom:' + z, n, '', `aria-pressed="${S.zoom === z}"`)).join('')}</span></div>
    <div class="lanes" data-scroll id="lanes"><div style="width:${S.zoom * 100}%"><div class="ruler"><span></span><div>${secs.map(k => btn('near:' + k, `${art(k)}. ${sec(k).t}`, '', `style="${at(s[k], 0)}" title="${sec(k).t}"`)).join('')}</div></div><div style="position:absolute;left:138px;right:0;top:0;bottom:0;pointer-events:none"><span class="hdl" id="hdl" style="${at(here, 0)}"></span></div>
    ${ids().map(k => `<div class="tr"><span>${mark(k)}${name(k)}</span><div>${lane(k)}</div></div>`).join('')}<div class="tr fin"><span>${mark('own')}${T(P.result.name)}</span><div>${fin}</div></div></div></div></div></div>`;
}
const x_k = d => Array.isArray(d.k) ? d.k[0] : d.k;
// Word under word. Sources that ask for nothing are named once below.
function score(x) {
  const g = groups(x), d = now().dec[x.id], quiet = ids().filter(k => ver(x, k) === x.b), who = o => `<span class="h">${marks(o.by)}${o.by.length > 1 ? L(`${o.by.length} sources`, `${o.by.length} sources`) : name(o.by[0])}</span>`; let body, n;
  const res_ = `<span class="h">${mark('own')}${T(P.result.name)}</span>`;
  if (x.move || x.b == null) { n = 'minmax(0,1fr)'; body = g.map(o => who(o) + `<span>${x.move ? T(x.lab[o.txt]) : o.txt == null ? `<span class="dm">${L('No text', 'Aucun texte')}</span>` : `<ins class="${hue(o.by[0])}">${esc(o.txt)}</ins>`}</span>`).join('') + res_ + `<span>${brackets(x).map(t => `<p>${t}</p>`).join('') || `<span class="dm">${L('No text', 'Aucun texte')}</span>`}</span>`; }
  else { const vs = { ...Object.fromEntries(g.slice(1).map(o => [o.k, o.txt])), m: d ? d.txt : x.b }, a = align(x.b, vs); n = `repeat(${a.length},auto)`;
    const row = k => a.map(o => typeof o === 'string' ? `<span class="dm">${esc(o)}</span>` : k === 'm' && !d ? `<span>${br('…')}</span>` : `<span>${!o[k] ? '<span class="dm">–</span>' : k === 'b' || o[k] === o.b ? esc(o[k]) : `<ins class="${k === 'm' ? hue(x_k(d)) : hue(k)}">${esc(o[k])}</ins>`}</span>`).join('');
    body = g.map(o => who(o) + row(o.k)).join('') + res_ + row('m'); }
  return `<div class="score"><h2>${T(x.what)}</h2><small>${head(x.sec)}</small><div class="lines" style="grid-template-columns:auto ${n}">${body}</div>${quiet.length ? `<div class="asp">${marks(quiet)}<span>${L('No change proposed: ', 'Aucun changement proposé : ')}${quiet.map(name).join(', ')}</span></div>` : ''}</div>`;
}

/* ---------- history ---------- */
const laneHue = b => { const s = P.srcs.find(s => s.branch === b); return s ? hue(s.id) : b === 'main' ? 'b' : b === P.result.branch ? 'own' : 's5'; };
function history_() {
  const g = [...P.commits], w = W(), livec = { id: 'now', live: 1, br: P.cur, p: [tip(P.cur).id, ...w.taken.map(t => t.id)], m: L('Working copy', 'Copie de travail'), d: TODAY, who: 'Iris Blanc' };
  g.push(livec); const n = g.length, H = 50, LX = 20, x = c => 10 + P.lanes.indexOf(c.br) * LX, y = i => (n - 1 - i) * H + H / 2, wd = P.lanes.length * LX + 6;
  const lines = g.flatMap((c, i) => c.p.map((p, j) => { const q = g.findIndex(k => k.id === p), [x1, y1, x2, y2] = [x(g[q]), y(q), x(c), y(i)], h = laneHue(j ? g[q].br : c.br), d = x1 === x2 ? `M${x1} ${y1}V${y2}` : j ? `M${x1} ${y1}V${y2 + 26}C${x1} ${y2 + 8} ${x2} ${y2 + 18} ${x2} ${y2}` : `M${x1} ${y1}C${x1} ${y1 - 18} ${x2} ${y1 - 8} ${x2} ${y1 - 26}V${y2}`; return `<path d="${d}" class="${h}" ${c.live ? 'stroke-dasharray="4 4"' : ''}/>`; }));
  const sel = g.find(c => c.id === S.cm) || livec;
  return `<div class="hist"><div class="gr" data-scroll><svg width="${wd}" height="${n * H}" aria-hidden="true">${lines.join('')}${g.map((c, i) => `<circle cx="${x(c)}" cy="${y(i)}" r="${c.live ? 5.5 : 6}" class="${laneHue(c.br)} ${c.live ? 'live' : ''}"/>`).join('')}</svg>${g.map(c => btn('cm:' + c.id, `<b>${esc(c.m)}${c.tag ? ` <small class="tag">${ic('tag')} ${c.tag}</small>` : ''}</b><span class="sha">${c.live ? '' : c.id}</span><small>${c.br}, ${T(c.who === 'Iris Blanc' ? c.who : (P.srcs.find(s => T(s.name) === c.who || s.name[0] === c.who)?.name || c.who))}</small><small>${T(c.d)}</small>`, 'cm', `style="padding-left:${wd + 10}px" aria-pressed="${sel === c}"`)).reverse().join('')}</div>${info(sel)}</div>`;
}
function info(c) {
  if (c.live) return `<aside class="info"><h2>${c.m}</h2><p>${L(`Everything you do on ${P.cur} is saved here as you work. A commit makes it permanent.`, `Votre travail sur ${P.cur} est enregistré ici au fur et à mesure. Un commit le rend définitif.`)}</p><h3>${L('Since the last commit', 'Depuis le dernier commit')}</h3><ul class="dl">${pend().map(i => { const [a, b] = told(i); return `<li><b>${a}</b><br><small>${b}</small></li>`; }).join('') || `<li>${L('Nothing yet.', 'Rien pour l’instant.')}</li>`}</ul></aside>`;
  const par = commit(c.p[0]), ch = par ? P.blocks.filter(x => x.what || x.b).map(x => [x, x.move && (c.none || par.none) ? [] : textAt(x, par), x.move && (c.none || par.none) ? [] : textAt(x, c)]).filter(([x, a, b]) => !same(a, b)) : [];
  const role = i => c.src ? i ? L(' (the version it started from)', ' (version de départ)') : '' : i ? L(' (taken in)', ' (intégré)') : '';
  return `<aside class="info" data-scroll><h2>${esc(c.m)}</h2><dl><dt>${L('Branch', 'Branche')}</dt><dd>${c.br}</dd><dt>${L('Author', 'Auteur')}</dt><dd>${c.who}</dd>${c.by ? `<dt>${L('Imported by', 'Importé par')}</dt><dd>${c.by}</dd>` : ''}<dt>${L('Date', 'Date')}</dt><dd>${T(c.d)}</dd>${c.file ? `<dt>${L('Original file', 'Fichier d’origine')}</dt><dd>${c.file}</dd>` : ''}<dt>Commit</dt><dd class="mono">${c.id}</dd><dt>${c.p.length > 1 ? 'Parents' : 'Parent'}</dt><dd>${c.p.map((p, i) => btn('cm:' + p, `<span class="mono">${p}</span> ${esc(commit(p).m)}`, 'lnk') + `<small>${role(i)}</small>`).join('<br>') || L('None, first commit', 'Aucun, premier commit')}</dd>${!c.src && !c.none ? `<dt>${L('Open points', 'Points ouverts')}</dt><dd>${left(c.c)}</dd>` : ''}</dl>
    <div class="stack">${btn('at:' + c.id, L('Read it', 'Lire'), 'plain')}${btn('cmp:' + c.id, L('Compare with today', 'Comparer avec aujourd’hui'), 'plain')}${btn('sheet:branch', L('New branch', 'Nouvelle branche'), 'plain')}</div>
    <h3>${c.p.length ? L(`Changes from “${esc(par.m)}”`, `Changements depuis « ${esc(par.m)} »`) : ''}</h3><ul class="dl">${ch.map(([x, a, b]) => `<li><b>${T(x.what) || head(x.sec)}</b>${x.move ? `<p>${T(x.lab[b[0]]) || esc(b[0])}</p>` : delta(x, a, b).map(t => `<p>${t}</p>`).join('')}</li>`).join('') || (par ? `<li>${c.files ? L('See the file.', 'Voir le fichier.') : L('No change to the text.', 'Aucun changement dans le texte.')}</li>` : '')}</ul></aside>`;
}

/* ---------- room screen: a published copy ---------- */
const screen = (id, c) => { const x = X(id), d = c.dec[id]; return `<header><b>${head(x.sec, c)}</b>${stTag(x, c)}</header><div class="big">${x.row ? x.row + ': ' : ''}${x.move ? brackets(x, c)[0] : (d && !x.multi ? [mix(x.b, d.txt, x_k(d), false) || `<del>${esc(x.b)}</del>`] : tracked(x, c)).join('<br>')}</div><div class="poss">${groups(x, c).filter(o => !(x.multi && o.k === 'b')).map(o => `<div><span>${marks(o.by)}${o.by.length > 2 ? '' : o.by.map(name).join(', ')}</span><p>${o.k === 'b' ? x.move ? T(x.lab[o.txt]) : esc(o.txt ?? L('No text', 'Aucun texte')) : mine(x, o.k, c)}</p></div>`).join('')}</div>`; };
const shownNow = () => screen(P.air.id, P.air.c) === screen(S.sel, now());
const room = () => `<div class="room"><section><p>${L('On the room screen now', 'À l’écran dans la salle')}</p><div class="tv">${screen(P.air.id, P.air.c)}</div></section><section><p>${L('Only you see this side', 'Vous seul voyez ce côté')}</p><div class="tv prev" id="draft">${screen(S.sel, now())}</div><span id="show">${showBtn()}</span><div class="prv" data-scroll>${card(X(S.sel))}</div></section></div>`;
const showBtn = () => btn('show:', ic('room') + (shownNow() ? L('Shown in the room', 'À l’écran') : L('Show this to the room', 'Projeter en salle')), 'prime', `style="width:100%" ${shownNow() ? 'disabled' : ''}`);

/* ---------- import ---------- */
function importSheet() {
  const box = P.inbox, f = box[S.file]; if (!f) return `<div class="bd"><h2>${L('Import documents', 'Importer des documents')}</h2><p>${L('Every file received has been imported.', 'Tous les fichiers reçus sont importés.')}</p><p style="margin-top:8px"><small>${L('Word, LibreOffice Writer, Markdown and text files.', 'Fichiers Word, LibreOffice Writer, Markdown et texte.')}</small></p></div><div class="do">${btn('sheet:', L('Close', 'Fermer'), 'plain')}</div>`;
  const kind = { back: L('A returned copy of your document', 'Une copie renvoyée de votre document'), new: L('A new contribution, written separately', 'Une contribution écrite à part'), many: L('Several versions of one document', 'Plusieurs versions d’un même document') }, q = (h, b) => `<div class="q"><h3>${h}</h3><div>${b}</div></div>`, prev = f.src && tip(src(f.src).branch);
  const chg = f.kind === 'back' ? Object.entries(f.pos).map(([id, t]) => { const x = X(id), old = ver(x, f.src, prev.c); return `<div class="chg"><b>${T(x.what)}</b> ${f.silent.includes(id) ? `<span class="flag">${L('Not marked as a change in the file', 'Non signalé dans le fichier')}</span>` : ''}<p>${mix(old, t, f.src)}</p></div>`; }).join('') : '';
  const place = f.place?.map((r, i) => `<div class="chg"><p>${esc(r.t)}</p><small>${T(r.why)}</small>${r.same ? '' : `<br><select data-place="${i}" aria-label="${L('Place in', 'Placer dans')}"><option value="">${L('Choose a chapter', 'Choisir un chapitre')}</option>${P.secs.map(s => `<option value="${s.id}" ${r.to === s.id ? 'selected' : ''}>${head(s.id)}</option>`).join('')}<option value="-" ${r.to === '-' ? 'selected' : ''}>${L('Leave out, keep in the original', 'Laisser dans l’original')}</option></select>`}</div>`).join('');
  const ready = f.kind === 'new' ? f.place.every(r => r.to) : !!f.base, target = f.src ? src(f.src).branch : f.branch;
  const body = f.kind === 'many' ? q(L('Order', 'Ordre'), `<p>${L('Oldest first. Dates come from the files and may be wrong.', 'Du plus ancien au plus récent. Les dates viennent des fichiers et peuvent être fausses.')}</p>${f.files.map((v, i) => `<div class="chg">${i + 1}. <b>${v.n}</b><br><small>${T(v.d)}. ${T(v.c)}</small></div>`).join('')}`) + q(L('Result', 'Résultat'), `<p>${L(`Three commits on a new branch, <b>${f.branch}</b>. It has no link with the current text until you make one.`, `Trois commits sur une nouvelle branche, <b>${f.branch}</b>. Aucun lien avec le texte actuel tant que vous n’en créez pas.`)}</p>`)
    : q(L('From', 'De'), `<p style="display:flex;gap:8px;align-items:center">${mark(f.src)}<b>${name(f.src)}</b> <small>${L('last file:', 'dernier fichier :')} ${T(prev.d)}</small></p>`) + (f.kind === 'back' ? q(L('Started from', 'Version de départ'), f.bases.map(b => `<label><input type="radio" name="base" data-base="${b.id}" ${f.base === b.id ? 'checked' : ''}><span><b>${commit(b.id).m}</b>, ${T(commit(b.id).d)}<br><small>${T(b.why)}</small></span></label>`).join('')) + q(L('Changes', 'Changements'), `<p>${L(`Compared with the previous text from ${name(f.src)}.`, `Par rapport au texte précédent. Source : ${name(f.src)}.`)}</p>${chg}`) : q(L('Where it goes', 'Emplacement'), place)) + (f.keep.length + f.lose.length ? q(L('File content', 'Contenu du fichier'), [...f.keep, ...f.lose].map(t => `<p>${T(t)}</p>`).join('')) : '');
  return `<div class="impg"><nav><h2>${L('Import', 'Importer')}</h2>${box.map((b, i) => btn('file:' + i, `<b>${esc(b.name)}</b><small>${b.kind === 'back' && !b.base ? L('Needs an answer', 'Réponse attendue') : b.src ? name(b.src) : L('New branch', 'Nouvelle branche')}</small>`, 'li', i === S.file ? 'aria-current="true"' : '')).join('')}</nav><div class="bd" data-scroll><h2>${kind[f.kind]}</h2><p style="margin-bottom:6px"><small>${L('The original file is kept as it is.', 'Le fichier d’origine est conservé tel quel.')}</small></p>${body}</div></div>
    <div class="do"><span class="say">${ready ? L(`The ${T(P.result.name).toLowerCase()} does not change.`, `${T(P.result.name)} : aucun changement.`) : f.kind === 'new' ? L('Choose a place for every passage.', 'Choisissez un emplacement pour chaque passage.') : L('Choose the version this file started from.', 'Choisissez la version de départ de ce fichier.')}</span>${btn('sheet:', L('Cancel', 'Annuler'), 'plain')}${btn('import:', L(`Commit to ${target}`, `Valider sur ${target}`), 'prime', ready ? '' : 'disabled')}</div>`;
}

/* ---------- sheets, menus ---------- */
const input = (id, l, v) => `<label class="f" for="${id}">${l}</label><input type="text" id="${id}" value="${esc(v)}">`;
const counted = () => { const t = pend().filter(i => i.startsWith('t-') && !W().skip[i]).length; return `${L(`${pts(left(candidate()))} will stay in this commit, with every alternative.`, `${pts(left(candidate()))} dans ce commit, avec toutes les variantes.`)}${t ? ' ' + L(`It takes in ${t} new ${t === 1 ? 'text' : 'texts'}.`, `Il intègre ${t} nouveau${t > 1 ? 'x' : ''} texte${t > 1 ? 's' : ''}.`) : ''}`; };
const SHEETS = {
  commit: () => { const p = pend(), n = p.filter(i => !W().skip[i]).length; return [L(`Commit to ${P.cur}`, `Valider sur ${P.cur}`), p.length ? `<p id="cnt">${counted()}</p><div class="pickl">${p.map(i => { const [a, b] = told(i); return `<label><input type="checkbox" data-skip="${i}" ${W().skip[i] ? '' : 'checked'}><span><b>${a}</b><small>${b}</small></span></label>`; }).join('')}</div>${input('msg', 'Message', P.cur === P.result.branch && !P.done ? P.next : '')}` : `<p>${L('Nothing has changed since the last commit.', 'Rien n’a changé depuis le dernier commit.')}</p>`, p.length ? btn('commit:', L(`Commit ${n}`, `Valider ${n}`), 'prime', n ? '' : 'disabled') : '']; },
  agree: () => { const x = X(S.org); return [neg() ? L('Record agreement', 'Acter l’accord') : L('Approve this text', 'Approuver ce texte'), `<p>${T(x.what)}</p><p style="font:17px/1.45 var(--dc);margin-top:6px">${x.move ? T(x.lab[res(x)]) : x.multi ? res(x).map(esc).join('<br>') : mix(x.b, res(x), x_k(now().dec[x.id])) || L('No text', 'Aucun texte')}</p>${input('why', L('Reason or condition (optional)', 'Raison ou condition (facultatif)'), now().dec[x.id].why || '')}`, btn('agree:' + x.id, neg() ? L('Record agreement', 'Acter l’accord') : L('Approve', 'Approuver'), 'prime')]; },
  park: () => [L('Park this point', 'Réserver ce point'), `<p>${T(X(S.org).what)}. ${L('It stays open until you come back to it.', 'Il reste ouvert jusqu’à ce que vous y reveniez.')}</p>${input('why', L('Waiting for', 'En attente de'), '')}`, btn('park:' + S.org, L('Park', 'Réserver'), 'prime')],
  branch: () => { const c = commit(S.at || S.cmp || (S.view === 'history' && S.cm)) || tip(P.cur); return [L('New branch', 'Nouvelle branche'), `<p>${L('Starts from', 'Part de')} <b>${esc(c.m)}</b>. ${L('The other branches do not change.', 'Les autres branches ne changent pas.')}</p>${input('bname', L('Name', 'Nom'), neg() ? 'friday-package' : 'shorter-text')}`, btn('branch:' + c.id, L('Create and switch', 'Créer et basculer'), 'prime')]; },
  origin: () => { const x = X(S.org), a = ancestors(tip(P.cur).id), rows = P.commits.map(c => [c, textAt(x, c)]).filter(([c, t], i) => { const p = commit(c.p[0]); return !p ? t.length : !same(t, textAt(x, p)) || (!c.src && !c.none && !same(c.c.dec[x.id], p.c.dec[x.id])); }).reverse(), li = ([c, t]) => { const d = !c.src && !c.none && c.c.dec[x.id]; return `<li class="${laneHue(c.br)}"><small>${T(c.d)}, ${c.br}, ${c.who}</small>${btn('cm:' + c.id, esc(c.m), 'lnk')}${t.map(p => `<p>${x.move ? T(x.lab[p]) || esc(p) : esc(p)}</p>`).join('') || `<p>${L('No text', 'Aucun texte')}</p>`}${d ? `<small>${ST[status(x, c.c)]()}${d.why ? '. ' + esc(d.why) : ''}</small>` : ''}</li>`; }, inn = rows.filter(r => a.has(r[0].id)), out = rows.filter(r => !a.has(r[0].id));
    return [T(x.what) || head(x.sec), `<p>${L(`Commits behind this text on <b>${P.cur}</b>.`, `Commits à l’origine de ce texte sur <b>${P.cur}</b>.`)}</p><ol class="org">${inn.map(li).join('')}</ol>${out.length ? `<p>${L('On other branches only. Not part of this text.', 'Sur d’autres branches seulement. Hors de ce texte.')}</p><ol class="org">${out.map(li).join('')}</ol>` : ''}`, '']; },
};
function sheet() {
  if (!S.sheet) return ''; if (S.sheet === 'import') return `<div class="veil" data-a="sheet:"></div><div class="sheet ${P.inbox.length ? 'wide' : ''}" role="dialog" aria-modal="true" aria-label="${L('Import documents', 'Importer des documents')}">${importSheet()}</div>`;
  const [t, b, go] = SHEETS[S.sheet](); return `<div class="veil" data-a="sheet:"></div><div class="sheet" role="dialog" aria-modal="true" aria-labelledby="sh"><div class="bd"><h2 id="sh">${t}</h2>${b}</div><div class="do">${btn('sheet:', go ? L('Cancel', 'Annuler') : L('Close', 'Fermer'), 'plain')}${go}</div></div>`;
}
const branchItems = () => [...Object.keys(P.work).map(b => [b, 'switch:' + b, '', P.cur === b && !S.at]), 0, ...['main', ...P.srcs.map(s => s.branch)].map(b => [b, 'at:' + tip(b).id, '', S.at === tip(b).id]), 0, [L('New Branch…', 'Nouvelle branche…'), 'sheet:branch', '⇧⌘B']];
const MENUS = () => ({
  File: [L('File', 'Fichier'), [[L('Import Documents…', 'Importer des documents…'), 'sheet:import', '⇧⌘I'], 0, [L('Export Clean Text…', 'Exporter le texte net…'), '', ''], [L('Export with Brackets…', 'Exporter avec crochets…'), '', '⌘E'], [L('Export Column Table…', 'Exporter le tableau…'), '', '']]],
  View: [L('View', 'Présentation'), [...VIEWS().map(([v, n], i) => [n, 'view:' + v, '⌘' + (i + 1), S.view === v]), 0, [L('Sidebar', 'Barre latérale'), 'side:', '⌃⌘S', S.side], [L('Session Panel', 'Panneau de session'), 'panel:', '⌥⌘S', S.panel], [L('Lens', 'Loupe'), 'lens:', '⌘L', !!S.lens]]],
  Branch: [L('Branch', 'Branche'), branchItems()],
  Session: [L('Session', 'Session'), [[L('Commit…', 'Valider…'), 'sheet:commit', '⌘↩'], 0, [L('Next Point', 'Point suivant'), 'step:1', '⌥↓'], [L('Previous Point', 'Point précédent'), 'step:-1', '⌥↑'], [L('Origin of This Clause', 'Origine de la clause'), 'origin:' + S.sel, '⌥⌘O'], 0, [L('Show Point to the Room', 'Projeter le point en salle'), 'show:', '⇧⌘↩']]],
});
const menu = l => `<div class="menu glass" role="menu">${l.map(i => i ? `<button type="button" role="menuitem" data-a="${i[1]}" ${i[1] ? '' : 'disabled'}><span class="ck">${i[3] ? ic('check') : ''}</span><span>${i[0]}</span><kbd>${i[2] || ''}</kbd></button>` : '<hr>').join('')}</div>`;
const drop = (k, n, items, c = '') => `<span class="mi">${btn('menu:' + k, n, c, `aria-haspopup="menu" aria-expanded="${S.menu === k}"`)}${S.menu === k ? menu(items) : ''}</span>`;

/* ---------- window ---------- */
function sidebar() {
  const row = (a, i, n, end = '', cur) => btn(a, `${i}<b>${n}</b><span class="n">${end}</span>`, 'r', cur ? 'aria-current="true"' : '');
  return `<nav class="side" aria-label="${L('Project', 'Projet')}"><div class="hd">${lights}${icon('side:', 'side', L('Hide sidebar', 'Masquer la barre latérale'))}</div><h3 style="margin-top:4px">${L('Projects', 'Projets')}</h3>${Object.values(PROJECTS).map(p => btn('proj:' + p.key, `${ic('page')}<b>${T(p.name)}<small>${T(p.what)}</small></b>`, 'r pj', p === P ? 'aria-current="true"' : '')).join('')}
    <h3>${L('Working branches', 'Branches de travail')}</h3>${Object.keys(P.work).map(b => row('switch:' + b, ic('branch'), b, '', P.cur === b && !S.at)).join('')}<h3>${L('Received texts', 'Textes reçus')}</h3>${row('at:' + P.commits[0].id, mark('b'), name('b'), T(P.commits[0].d), S.at === P.commits[0].id)}${P.srcs.map(s => { const t = tip(s.branch); return row('at:' + t.id, mark(s.id), T(s.name), ahead(s.id) && P.cur === P.result.branch ? `<span class="new">${L('new', 'nouveau')}</span>` : T(t.d), S.at === t.id); }).join('')}
    <h3>${neg() ? L('Articles', 'Articles') : L('Chapters', 'Chapitres')}</h3>${order().map(s => { const l = points().filter(x => x.sec === s), n = l.filter(x => !settled(x)).length; return row('near:' + s, '', `${art(s)}. ${sec(s).t}`, n || (l.length ? '✓' : ''), X(S.sel).sec === s && !S.at); }).join('')}
    <div class="imp">${btn('sheet:import', ic('into') + L('Import documents', 'Importer des documents') + (P.inbox.length ? ` (${P.inbox.length})` : ''), 'plain')}</div></nav>`;
}
const VIEW = { write: () => `<div class="scroll" data-scroll id="sc">${arrivals2()}${writeView()}</div>`, track: () => `<div class="scroll" data-scroll id="sc">${trackView()}</div>`, cols, tracks, room, history: history_ };
const arrivals2 = () => S.at || S.cmp ? '' : arrivals().replaceAll('max-width:none;width:100%', 'max-width:720px');
function main() {
  const st = `<small data-state>${state()}</small>`, right = `<span class="end">${S.side ? st : ''}${S.view === 'write' && !S.at && !S.cmp ? icon('panel:', 'panel', L('Session panel', 'Panneau de session'), 'round') : ''}${btn('sheet:commit', ic('commit') + L('Commit', 'Valider'), 'prime')}</span>`;
  return S.side ? `<div class="main"><div class="bar">${viewSeg()}${lensBtn()}${right}</div>${VIEW[S.view]()}</div>`
    : `<div class="main"><div class="bar">${lights}${icon('side:', 'side', L('Show sidebar', 'Afficher la barre latérale'))}${drop('br', `${ic('branch')}<b>${S.at ? commit(S.at).br : P.cur}</b><small data-state>${state()}</small>`, branchItems(), 'bbtn glass')}${right}</div>${VIEW[S.view]()}<div class="dock">${viewSeg()}${lensBtn()}</div></div>`;
}
const hash = () => [S.proj, S.view, S.lang, S.look || 'auto', S.side ? 'side' : 'page', S.lens ? 'lens' : ''].filter(Boolean).join('-');
function draw() {
  const r = document.documentElement, scroll = $$('[data-scroll]').map(e => [e.scrollTop, e.scrollLeft]), prev = document.body.dataset.v, keep = document.activeElement?.dataset?.a, key = S.proj + S.view + S.side + S.at + S.cmp + S.sheet;
  r.lang = S.lang; S.look ? r.dataset.theme = S.look : delete r.dataset.theme;
  const two = (k, o) => `<span class="pair">${o.map(([v, n]) => btn(`${k}:${v}`, n, '', `aria-pressed="${S[k] === v}"`)).join('')}</span>`;
  document.body.innerHTML = `<header class="frame"><a href="index.html#${S.lang}">${L('Overview', 'Vue d’ensemble')}</a><b>${L('Final proposal', 'Proposition finale')}</b><span class="sp"></span>${two('look', [['', 'Auto'], ['light', L('Light', 'Clair')], ['dark', L('Dark', 'Sombre')]])}${two('lang', [['en', 'English'], ['fr', 'Français']])}</header>
    <main class="desk"><div class="mbar"><b>DocGit</b>${Object.entries(MENUS()).map(([k, [n, i]]) => drop(k, n, i)).join('')}<time>${L('Tue 17 Mar', 'Mar. 17 mars')} 10:42</time></div><section class="win ${S.side ? '' : 'bare'} v-${S.view}" aria-label="DocGit">${S.side ? sidebar() : ''}${main()}${sheet()}</section></main>`;
  document.body.dataset.v = key; if (prev === key) $$('[data-scroll]').forEach((e, i) => { if (scroll[i]) [e.scrollTop, e.scrollLeft] = scroll[i]; });
  after(); if (keep) $(`[data-a="${CSS.escape(keep)}"]`)?.focus({ preventScroll: true });
}
function after() {
  const f = $('#float'), sc = $('#sc');
  if (f) { const m = $$('.pt.on').at(-1) || $(`[data-b="${S.sel}"]`) || $(`[data-s="${X(S.sel).sec}"]`), o = sc.getBoundingClientRect(), r = m.getBoundingClientRect(); f.style.top = r.bottom - o.top + sc.scrollTop + 10 + 'px'; f.style.left = Math.max(16, Math.min(o.width - f.offsetWidth - 20, r.left - o.left)) + 'px'; }
  if ($('.margin')) { // notes sit level with their change and are pushed apart when they would overlap
    const pg = $('.pg'), o = pg.getBoundingClientRect(), it = $$('.nt').map(e => { const id = e.dataset.nt, m = $(`.paper [data-a="open:${id}"]`) || $(`.paper [data-b="${id}"]`) || $(`.paper [data-s="${X(id).sec}"]`), r = m.getBoundingClientRect(); return { e, y: r.top - o.top, x: r.right - o.left, h: e.offsetHeight, on: id === S.sel }; }).sort((a, b) => a.y - b.y), at = Math.max(0, it.findIndex(i => i.on)), t = it.map(i => i.y - 6);
    for (let i = at + 1; i < it.length; i++) t[i] = Math.max(t[i], t[i - 1] + it[i - 1].h + 8); for (let i = at - 1; i >= 0; i--) t[i] = Math.min(t[i], t[i + 1] - it[i].h - 8); if (t[0] < 0) for (let i = 0, y = 0; i < it.length; i++) { t[i] = Math.max(t[i], y); y = t[i] + it[i].h + 8; }
    const bx = $('.margin').getBoundingClientRect().left - o.left; it.forEach((i, n) => i.e.style.top = t[n] + 'px'); $('.margin').style.height = Math.max(...it.map((i, n) => t[n] + i.h)) + 'px'; $('.lead').innerHTML = it.map((i, n) => `<path class="${i.on ? 'on' : ''}" d="M${Math.min(i.x + 3, bx - 40)} ${i.y + 14}L${bx - 34} ${i.y + 14}L${bx} ${t[n] + 16}"/>`).join('');
  }
  $$('.arc').forEach(a => { const w = a.parentNode.clientWidth, h = a.parentNode.clientHeight, x = a.dataset.from / 100 * w, z = a.dataset.to / 100 * w; a.innerHTML = `<path d="M${x} ${h - 5}C${x} -6 ${z} -6 ${z} ${h - 7}M${z - 4} ${h - 12}L${z} ${h - 6}L${z + 4} ${h - 12}"/>`; });
  if ($('#lz')) { const l = $('#lz'), p = $('.sheetw>.paper'), s = $(`[data-s="${S.lsec}"]`, p), o = p.getBoundingClientRect(), r = s.getBoundingClientRect(); l.style.top = r.top - o.top - 18 + 'px'; l.style.minHeight = r.height + 26 + 'px';
    let on = 0; l.onpointerdown = e => { if (!e.target.closest('button')) { on = 1; l.setPointerCapture(e.pointerId); e.preventDefault(); } }; l.onpointerup = l.onpointercancel = () => on = 0; l.onpointermove = e => { if (!on) return; const t = $$('[data-s]', p).find(q => { const b = q.getBoundingClientRect(); return e.clientY >= b.top && e.clientY < b.bottom; }); if (t && t.dataset.s !== S.lsec) { S.lsec = t.dataset.s; draw(); } }; }
}
const reveal = () => { const e = $('.lz') || $('[data-cur]'), s = e?.closest('[data-scroll]'); if (e) { const r = e.getBoundingClientRect(), o = s.getBoundingClientRect(); if (r.top < o.top + 70 || r.bottom > o.bottom - 200) s.scrollTop += r.top - o.top - o.height * .3; } const h = $('#hdl'), l = $('#lanes'); if (h) { const r = h.getBoundingClientRect(), o = l.getBoundingClientRect(); if (r.left < o.left + 150 || r.right > o.right) l.scrollLeft += r.left - o.left - o.width / 2; } };

/* ---------- actions ---------- */
const settle = (x, k, txt) => { const n = now(); n.dec[x.id] = { k, txt: clone([txt])[0], why: '' }; delete n.park[x.id]; };
const sha = () => Array.from({ length: 7 }, () => '0123456789abcdef'[Math.random() * 16 | 0]).join('');
const today = () => { S.at = S.cmp = ''; };
const ACT = {
  proj: k => { S.proj = k; P = PROJECTS[k]; S.sel = P.sel; S.lens = S.lsec = ''; S.card = 0; S.off = {}; S.cm = ''; S.file = 0; S.only = 'all'; today(); }, view: v => { S.view = v; S.card = 0; today(); if (v !== 'write') S.lens = ''; if (v === 'track' || v === 'cols' || v === 'tracks') fix(); }, lang: v => { S.lang = v; }, look: v => { S.look = v; }, idle: () => {},
  side: () => { S.side = S.side ? 0 : 1; }, panel: () => { S.view = 'write'; S.panel = S.panel ? 0 : 1; today(); }, menu: v => { S.menu = S.menu === v ? '' : v; }, sheet: v => { S.sheet = v; }, zoom: v => { S.zoom = +v; }, only: v => { S.only = v; }, off: k => { S.off[k] = !S.off[k]; }, file: i => { S.file = +i; },
  sel: id => { S.sel = id; }, open: id => { S.sel = id; S.card = 1; S.lens = ''; }, close: () => { S.card = 0; }, near: s => { const l = points().filter(x => x.sec === s); if (l.length) S.sel = (l.find(x => !settled(x)) || l[0]).id; S.lsec = s; today(); if (S.view === 'write') setTimeout(() => $(`[data-s="${s}"]`)?.scrollIntoView({ block: 'center' })); if (S.view === 'room' || S.view === 'history') return; },
  step: d => { const l = points().map(x => x.id), i = l.indexOf(S.sel); S.sel = l[(i + +d + l.length) % l.length]; if (S.view === 'write') S.card = 1; },
  lens: () => { S.lens = S.lens ? '' : ids()[0]; S.view = 'write'; S.card = 0; today(); S.lsec ||= X(S.sel).sec; }, through: k => { S.lens = k; }, lmove: d => { const o = order(), i = o.indexOf(S.lsec); S.lsec = o[Math.max(0, Math.min(o.length - 1, i + +d))]; },
  at: id => { S.at = id; S.cmp = ''; S.view = 'write'; S.lens = ''; S.card = 0; }, cmp: id => { S.cmp = id; S.at = ''; S.view = 'write'; S.lens = ''; S.card = 0; }, today, cm: id => { S.cm = id; S.view = 'history'; S.sheet = ''; }, switch: b => { P.cur = b; today(); fix(); },
  pick: v => { const [id, k] = v.split(':'), x = X(id), n = now(), d = n.dec[id]; S.sel = id; if (settled(x) && !newer(x)) return ACT.reopen(id);
    if (x.multi) { const l = d ? [...d.k] : [], i = l.indexOf(k); i < 0 ? l.push(k) : l.splice(i, 1); l.length ? settle(x, l, l.map(q => ver(x, q))) : delete n.dec[id]; } else { const o = groups(x).find(o => o.k === k); chosen(x, o) ? delete n.dec[id] : settle(x, k, o.txt); } },
  draft: id => settle(X(id), 'own', W().own[id]), note: v => { [S.sheet, S.org] = v.split(':'); }, agree: id => { Object.assign(now().dec[id], { ok: 1, why: $('#why').value.trim() }); S.sheet = ''; }, park: id => { delete now().dec[id]; now().park[id] = $('#why').value.trim(); S.sheet = ''; }, unpark: id => { delete now().park[id]; }, reopen: id => { delete now().dec[id].ok; }, renew: id => { delete now().dec[id]; }, keep: id => { now().dec[id].ack = ver(X(id), now().dec[id].k); }, origin: id => { S.org = id; S.sheet = 'origin'; },
  show: () => { P.air = { id: S.sel, c: clone(now()) }; S.view = 'room'; },
  take: k => { const t = ahead(k), n = now(), ch = P.blocks.filter(x => ver(x, k) !== ver(x, k, t.c)); ch.forEach(x => { if (!x.move && ver(x, k) != null && x.b != null) (x.was ||= {})[k] = bit(x, ver(x, k)); }); n.pos[k] = clone(t.c.pos[k]); W().taken = W().taken.filter(q => q.src !== k).concat({ src: k, id: t.id, ids: ch.map(x => x.id) }); S.sel = ch[0]?.id || S.sel; if (S.view === 'write') S.view = 'cols'; },
  commit: () => { const w = W(), h = candidate(), got = w.taken.filter(t => !w.skip['t-' + t.src]), id = sha(); P.commits.push({ id, br: P.cur, p: [tip(P.cur).id, ...got.map(t => t.id)], m: $('#msg').value || L('No message', 'Sans message'), d: TODAY, who: 'Iris Blanc', c: h }); w.base = clone(h); w.taken = w.taken.filter(t => !got.includes(t)); w.skip = {}; P.done = 1; S.cm = id; S.sheet = ''; S.view = 'history'; },
  branch: id => { const c = commit(id); let n = $('#bname').value.trim().toLowerCase().replace(/[^\p{L}\d]+/gu, '-').replace(/^-|-$/g, '') || 'idea'; while (P.lanes.includes(n)) n += '-2'; const h = clone(c.c); if (c.src) P.blocks.forEach(x => { if (x.what && !x.multi && ver(x, c.src, c.c) !== x.b) h.dec[x.id] = { k: c.src, txt: ver(x, c.src, c.c), why: '' }; }); P.lanes.push(n); P.from[n] = id; P.work[n] = { now: h, base: clone(h), taken: [], skip: {}, own: {} }; P.cur = n; S.cm = 'now'; S.sheet = ''; today(); fix(); S.view = 'history'; },
  import: () => { const f = P.inbox[S.file]; P.inbox.splice(S.file, 1); S.file = 0;
    if (f.kind === 'many') { P.lanes.push(f.branch); let p = []; f.files.forEach(v => { const id = sha(); P.commits.push({ id, br: f.branch, p, m: v.n.replace('.docx', ''), d: v.d, who: L('Unknown', 'Inconnu'), by: 'Iris Blanc', file: v.n, none: 1, files: 1, c: full() }); p = [id]; }); S.sheet = ''; S.view = 'history'; S.cm = p[0]; return; }
    const br = src(f.src).branch, prev = tip(br), c = clone(prev.c), id = sha(); c.pos[f.src] = { ...c.pos[f.src], ...f.pos }; P.commits.push({ id, br, src: f.src, p: [prev.id, ...(ancestors(prev.id).has(f.base) ? [] : [f.base])], m: f.m, d: TODAY, who: src(f.src).name[0], by: 'Iris Blanc', file: f.name, c }); S.sheet = P.inbox.length && P.inbox[0].kind !== 'many' ? 'import' : ''; if (!S.sheet) { S.view = 'cols'; today(); } },
};
const fix = () => { if (!isPt(X(S.sel))) S.sel = points()[0].id; };
let opener;
function act(a) {
  const [k, ...v] = a.split(':'), open = S.sheet; if (k !== 'menu') S.menu = ''; if (['sheet', 'origin', 'note'].includes(k) && !open) opener = document.activeElement?.dataset?.a;
  ACT[k](v.join(':')); draw(); history.replaceState?.(null, '', '#' + hash()); if (['sel', 'step', 'view', 'near', 'proj', 'take', 'lens', 'lmove', 'zoom', 'side'].includes(k) && !(k === 'near' && S.view === 'write')) reveal();
  if (S.sheet && S.sheet !== open) ($('.sheet input[type=text]') || $('.sheet .prime:not(:disabled)') || $('.sheet button')).focus(); if (open && !S.sheet && opener) $(`[data-a="${CSS.escape(opener)}"]`)?.focus({ preventScroll: true }); if (S.menu) $('.menu button:not(:disabled)')?.focus();
}
addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (b) { if (b.matches('tr') && e.target.closest('textarea')) return; if (!(b.matches('tr') && S.sel === b.dataset.a.slice(4))) act(b.dataset.a); } else if (S.menu) act('menu:' + S.menu); else if (S.card && !e.target.closest('#float')) act('close:'); });
addEventListener('keydown', e => {
  if (e.key === 'Escape') { if (S.menu) act('menu:' + S.menu); else if (S.sheet) act('sheet:'); else if (S.lens) act('lens:'); else if (S.card) act('close:'); return; }
  if (S.menu && /^Arrow(Up|Down)$/.test(e.key)) { e.preventDefault(); const f = $$('.menu button:not(:disabled)'), i = f.indexOf(document.activeElement); f[(i + (e.key === 'ArrowDown' ? 1 : -1) + f.length) % f.length].focus(); return; }
  if (S.sheet) { if (e.key === 'Tab') { const f = $$('.sheet button:not(:disabled),.sheet input,.sheet select'), i = f.indexOf(document.activeElement); if (e.shiftKey ? i <= 0 : i === f.length - 1) { e.preventDefault(); f.at(e.shiftKey ? -1 : 0).focus(); } } if ((e.metaKey || e.ctrlKey) && e.key === 'Enter' && S.sheet === 'commit') $('.sheet .prime:not(:disabled)')?.click(); return; }
  if (e.altKey && /^Arrow(Up|Down)$/.test(e.key)) { e.preventDefault(); act('step:' + (e.key === 'ArrowDown' ? 1 : -1)); }
  else if (S.lens && /^Arrow(Up|Down)$/.test(e.key)) { e.preventDefault(); act('lmove:' + (e.key === 'ArrowDown' ? 1 : -1)); }
  else if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') { e.preventDefault(); act(e.shiftKey ? 'show:' : 'sheet:commit'); }
  else if (e.ctrlKey && e.metaKey && e.key.toLowerCase() === 's') { e.preventDefault(); act('side:'); }
  else if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('span[data-a]')) { e.preventDefault(); act(e.target.dataset.a); }
});
const follow = () => { $$('[data-state]').forEach(n => n.textContent = state()); $$('[data-left]').forEach(n => n.textContent = pts(left())); const p = $('.panel'); if (p) p.outerHTML = session(); };
addEventListener('input', e => {
  const d = e.target.dataset, t = e.target;
  if (d.ed) { const x = X(d.ed), s = t.textContent.replace(/\s+/g, ' ').trim(); if (s === (res(x) ?? '')) return; if (isPt(x)) settle(x, 'own', s); else if (s === x.b) delete now().edit[x.id]; else now().edit[x.id] = s; follow(); }
  if (d.own) { const x = X(d.own), s = t.value.trim(); if (s) { settle(x, 'own', s); W().own[x.id] = s; } else delete now().dec[x.id]; $$('[data-acts]').filter(n => n.dataset.acts === x.id).forEach(n => n.outerHTML = acts(x)); $$('[data-res]').filter(n => n.dataset.res === x.id).forEach(n => n.innerHTML = resCell(x)); $$('.card .top .st').forEach(n => n.outerHTML = stTag(x)); $$('.opts [aria-pressed]').forEach(n => n.setAttribute('aria-pressed', 'false')); if ($('#draft')) { $('#draft').innerHTML = screen(S.sel, now()); $('#show').innerHTML = showBtn(); } if (S.view === 'tracks') $('.score').outerHTML = score(x); follow(); }
  if (d.skip) { t.checked ? delete W().skip[d.skip] : W().skip[d.skip] = 1; const p = $('.sheet .prime'), n = $$('[data-skip]').filter(c => c.checked).length; p.textContent = L('Commit ', 'Valider ') + n; p.disabled = !n; $('#cnt').innerHTML = counted(); }
  if (d.base) { P.inbox[S.file].base = d.base; draw(); $(`[data-base="${d.base}"]`).focus(); }
  if (d.place) { P.inbox[S.file].place[d.place].to = t.value; draw(); $(`[data-place="${d.place}"]`).focus(); }
});
addEventListener('beforeinput', e => { if (e.target.dataset?.ed && /insertParagraph|insertLineBreak|format/.test(e.inputType)) e.preventDefault(); });
addEventListener('paste', e => { if (e.target.closest?.('[data-ed]')) { e.preventDefault(); document.execCommand('insertText', false, e.clipboardData.getData('text/plain').replace(/\s+/g, ' ')); } });
addEventListener('resize', after);
{ const h = location.hash.slice(1).split('-'); if (PROJECTS[h[0]]) { S.proj = h[0]; P = PROJECTS[h[0]]; S.sel = P.sel; } if (VIEWS().some(v => v[0] === h[1])) S.view = h[1]; if (h.includes('fr') || (!h.includes('en') && navigator.language.startsWith('fr'))) S.lang = 'fr'; S.look = ['light', 'dark'].find(l => h.includes(l)) || ''; if (h.includes('page')) S.side = 0; if (h.includes('lens')) { S.lens = ids()[0]; S.lsec = X(S.sel).sec; } draw(); reveal(); document.fonts?.ready.then(after); }
