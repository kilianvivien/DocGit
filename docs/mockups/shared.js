// Shared engine for the four mockups: sample agreement, real word diff, decisions, commits, drawing.
// Interface text goes through L(en, fr). Document text is never translated (PRD section 8). All content is synthetic.
// A decision (dec) also stores the exact words chosen (val), so a party's later file can never change it.
// ok: provisionally agreed, as opposed to only proposed. why: reason or condition. ack: a newer position seen and set aside.
const S = { view: 'track', lang: 'en', look: '', glass: 45, sel: 'pay', dec: { price: 't', repair: 'c', contact: 'c' }, ok: { price: 1, repair: 1, contact: 1 }, val: {}, own: {}, edit: {}, park: { silence: 1 }, pos: {}, ack: {}, when: {}, sheet: '', cm: 'now', cur: 'compromise', made: [], extra: [], skip: {}, inc: [], from: {}, menu: '', mail: 1, at: '', cmp: '', tv: null, side: 1, only: 'all', off: {},
  why: { price: 'Council accepts 62,000 if the flood reserve stays open.', contact: 'Each Party pays for its own deputy.', silence: 'Waiting for the reporting period in Article 3.' } };
const L = (en, fr) => S.lang === 'fr' ? fr : en;
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const $ = (q, r = document) => r.querySelector(q), $$ = (q, r = document) => [...r.querySelectorAll(q)];

/* ---------- document ---------- */
const TITLE = 'Draft Agreement on Shared Monitoring of the River Marel';
const SECS = [['purpose', 'Purpose'], ['contacts', 'Contact points'], ['proofs', 'Reporting'], ['prices', 'Contributions'], ['payment', 'Due dates'], ['delivery', 'Access to data'], ['acceptance', 'Settlement of disputes'], ['cancel', 'Withdrawal']];
// Positions before the parties last moved. Older commits show these.
const range = (b, c, t, min, max, step, f, was = {}) => ({ b, c, t, min, max, step, f, was });
const REP = n => `Each Party shall publish its measurements within ${n} working days.`, DUE = n => `Contributions are due within ${n} days of the call for funds.`, ANS = n => `A Party has ${n} days to answer a complaint.`, EUR = n => n.toLocaleString('en-GB');
// b: proposal (merge base). c, t: text on the council and assembly branches when it differs. null: absent.
// num.was: the side's position at the previous session.
const BL = [
  { id: 'scope', sec: 'purpose', b: 'This Agreement establishes common monitoring of water quality on the River Marel and its tributaries.', t: 'This Agreement establishes common monitoring of water quality on the River Marel and its tributaries and connected groundwater.' },
  { id: 'work', sec: 'purpose', b: 'Monitoring covers flow, temperature, nutrients and industrial pollutants.' },
  { id: 'contact', sec: 'contacts', b: 'Each Party shall name one contact point within 30 days of entry into force.', c: 'Each Party shall name one contact point and one deputy within 30 days of entry into force.' },
  { id: 'proof', sec: 'proofs', b: REP(10), c: REP(20), t: REP(5), num: range(10, 20, 5, 1, 32, 1, REP, { c: 30 }) },
  { id: 'silence', sec: 'proofs', b: 'Data not contested within that period are deemed accepted.', c: null },
  { id: 'r1', sec: 'prices', row: 'Upstream Parties', b: '380,000' },
  { id: 'r2', sec: 'prices', row: 'Downstream Parties', b: '1,145,000' },
  { id: 'price', sec: 'prices', row: 'Observers', b: '42,000', t: '62,000', num: range(42000, null, 62000, 30000, 80000, 1000, EUR, { t: 75000 }) },
  { id: 'maint', sec: 'prices', row: 'Flood reserve', b: null, c: '65,000' },
  { id: 'pay', sec: 'payment', b: DUE(30), c: DUE(45), t: DUE(60), num: range(30, 45, 60, 15, 90, 1, DUE, { c: 40, t: 80 }) },
  { id: 'stage', sec: 'payment', b: 'Late payment suspends the right to vote.' },
  { id: 'weeks', sec: 'delivery', b: 'Measurements are open to the public free of charge.' },
  { id: 'monday', sec: 'delivery', b: 'Raw data are kept for ten years.' },
  { id: 'consent', sec: 'delivery', b: null, c: 'Access may be delayed where public safety requires it.' },
  { id: 'defect', sec: 'acceptance', b: ANS(15), t: ANS(30), num: range(15, null, 30, 5, 40, 1, ANS) },
  { id: 'repair', sec: 'acceptance', b: 'Unresolved disputes are referred to a joint committee.', c: 'Unresolved disputes are referred to a joint committee of five members.', t: 'Unresolved disputes are referred to a joint committee of five members.' },
  { id: 'notice', sec: 'cancel', b: 'Any Party may withdraw with 12 months’ written notice.' },
];
S.own.pay = 'Contributions are due within 45 calendar days of the call for funds.';
// Private notes. They belong to the operator and never reach the room screen or an export.
const NOTES = { pay: 'Assembly can live with 45 if we say calendar days. Ask Council first.', proof: 'Council came down from 30 to 20 since session 2.', silence: 'Parked in session 2 until Article 3 is settled.' };
const B = id => BL.find(x => x.id === id);
const ver = (x, v) => S.none ? x.b : v === 'm' ? (x.id in S.val ? S.val[x.id] : S.dec[x.id] ? ver(x, S.dec[x.id]) : S.edit[x.id] ?? x.b) : v !== 'b' && S.pos?.[x.id]?.[v] !== undefined ? S.pos[x.id][v] : v === 'own' ? S.own[x.id] ?? S.edit[x.id] ?? x.b : x[v] === undefined ? x.b : x[v];
const kind = x => { const c = ver(x, 'c') !== x.b, t = ver(x, 't') !== x.b; return c && t ? (ver(x, 'c') === ver(x, 't') ? 'both' : 'conflict') : c ? 'c' : t ? 't' : ''; };
const names = { b: () => L('Proposal', 'Proposition'), c: () => L('Council', 'Conseil'), t: () => L('Assembly', 'Assemblée'), own: () => L('New wording', 'Nouveau texte'), both: () => L('Council, Assembly', 'Conseil, Assemblée') };
const WHAT = {
  scope: () => L('Groundwater added to the scope', 'Eaux souterraines ajoutées au champ'), contact: () => L('A deputy contact point', 'Un point de contact suppléant'), proof: () => L('Time to publish measurements', 'Délai de publication des mesures'),
  silence: () => L('Silence counts as acceptance', 'Le silence vaut acceptation'), price: () => L('Contribution of observers', 'Contribution des observateurs'), maint: () => L('A flood reserve', 'Une réserve pour les crues'),
  pay: () => L('Time to pay contributions', 'Délai de versement des contributions'), move: () => L('Place of the due dates article', 'Place de l’article « Due dates »'), consent: () => L('Delayed access for public safety', 'Accès différé pour sécurité publique'),
  defect: () => L('Time to answer a complaint', 'Délai de réponse à une plainte'), repair: () => L('A committee of five members', 'Un comité de cinq membres'),
};
// Changes in document order. The move is a section-level change on council.
const CH = [];
BL.forEach(x => { if (x.id === 'pay') CH.push({ id: 'move', k: 'c', sec: 'payment' }); const k = kind(x); if (k) CH.push({ id: x.id, k, sec: x.sec, x }); });
const C = id => CH.find(c => c.id === id);
const secName = s => SECS.find(x => x[0] === s)[1];
const agreed = id => !!(S.dec[id] && S.ok[id]), left = () => CH.filter(c => !agreed(c.id));
// The party whose words were agreed has since moved. The agreement stands until someone reopens it.
const moved = id => { const x = B(id), v = S.dec[id]; return x && ['c', 't'].includes(v) && id in S.val && S.val[id] !== ver(x, v) && S.ack[id] !== ver(x, v) ? v : ''; };
const artOf = s => order(S.dec.move === 'c').indexOf(s) + 1;
const status = id => agreed(id) ? 'ok' : S.dec[id] ? 'prop' : S.park[id] ? 'park' : 'open';
const stName = id => ({ ok: L('Provisionally agreed', 'Accord provisoire'), prop: L('Proposed', 'Proposé'), park: L('Parked', 'Réservé'), open: L('Open', 'Ouvert') })[status(id)];
const res = x => ver(x, 'm');
const numIn = t => parseFloat((String(t).match(/\d[\d,]*/) || ['0'])[0].replace(/,/g, ''));
const num = x => { const n = { ...x.num, c: null, t: null }; ['c', 't'].forEach(v => { if (ver(x, v) !== x.b) n[v] = numIn(ver(x, v)); }); if (S.pos[x.id]) n.was = {}; return n; };
const order = moved => { const o = SECS.map(s => s[0]); if (moved) { o.splice(o.indexOf('payment'), 1); o.splice(o.indexOf('delivery') + 1, 0, 'payment'); } return o; };
const inSec = s => BL.filter(x => x.sec === s);

/* ---------- word diff (longest common subsequence) ---------- */
function diff(a, b) {
  const cut = s => s ? s.replace(/\.$/, ' .').split(' ') : []; // the full stop is its own token
  if (a === b) return a == null ? [] : [['=', cut(a)]];
  const p = cut(a), q = cut(b), n = p.length, m = q.length, g = Array.from({ length: n + 1 }, () => Array(m + 1).fill(0)), o = [];
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) g[i][j] = p[i] === q[j] ? g[i + 1][j + 1] + 1 : Math.max(g[i + 1][j], g[i][j + 1]);
  const put = (k, w) => { const l = o.at(-1); l && l[0] === k ? l[1].push(w) : o.push([k, [w]]); };
  let i = 0, j = 0;
  while (i < n || j < m) if (i < n && j < m && p[i] === q[j]) { put('=', p[i++]); j++; } else if (i < n && (j >= m || g[i + 1][j] >= g[i][j + 1])) put('-', p[i++]); else put('+', q[j++]);
  return o;
}
const say = d => d[1].map(esc).join(' ').replace(/(.) \.$/, '$1.');
const run = a => a.filter(Boolean).join(' ').replace(/ \.$/, '.');
// One version, with the words that differ from the agreed text marked.
function mine(x, v, dels = true) {
  const w = v === 'm' ? S.dec[x.id] || 'own' : v, k = w === 'own' ? 'own' : kind(x) === 'both' && w !== 'b' ? 'both' : w;
  return run(diff(x.b, ver(x, v)).map(d => d[0] === '=' ? say(d) : d[0] === '+' ? `<ins class="${k}">${say(d)}</ins>` : dels ? `<del class="${k}">${say(d)}</del>` : ''));
}
// Line up any number of versions on the words of the base. Shared words come back as strings, differences as { b, c, t, ... }.
// Changes that touch are grouped, so two parties who rewrite the same words differently always stay side by side.
function align(base, vs) {
  const cutUp = t => t ? t.replace(/\.$/, ' .').split(' ') : [], p = cutUp(base), ed = {}, iv = [], out = [], sp = w => w.join(' ').replace(/(\S) \.$/, '$1.');
  Object.entries(vs).forEach(([v, t]) => { let i = 0, last; ed[v] = []; if ((t ?? '') !== (base ?? '')) diff(base || null, t || null).forEach(([k, w]) => { if (k === '=') { i += w.length; last = 0; return; } if (!last) { last = { s: i, e: i, w: [] }; ed[v].push(last); iv.push(last); } if (k === '-') { i += w.length; last.e = i; } else last.w.push(...w); }); });
  const g = []; iv.sort((a, b) => a.s - b.s || a.e - b.e).forEach(e => { const l = g.at(-1); l && e.s <= l[1] ? l[1] = Math.max(l[1], e.e) : g.push([e.s, e.e]); });
  let i = 0; g.forEach(([a, z]) => { if (a > i) out.push(sp(p.slice(i, a))); const o = { b: sp(p.slice(a, z)) }; Object.keys(vs).forEach(v => { let j = a; const w = []; ed[v].filter(e => e.s >= a && e.e <= z).forEach(e => { w.push(...p.slice(j, e.s), ...e.w); j = e.e; }); o[v] = sp([...w, ...p.slice(j, z)]); }); out.push(o); i = z; });
  if (i < p.length) out.push(sp(p.slice(i))); return out;
}
const wrap = (x, vs, f) => run(align(x.b, vs).map(o => typeof o === 'string' ? esc(o) : f(o))).replace(/ \.(?=$|<)/g, '.');
const sides = x => ({ c: ver(x, 'c'), t: ver(x, 't') });
// Every position against the base in one run of text.
function tracked(x) {
  if (!kind(x)) return S.edit[x.id] !== undefined ? mine(x, 'own') : esc(x.b);
  if (agreed(x.id)) return esc(res(x) ?? ''); if (S.dec[x.id]) return mine(x, 'm') || esc(x.b);
  return wrap(x, sides(x), o => { const c = o.c !== o.b, t = o.t !== o.b, k = c && t ? (o.c === o.t ? 'both' : 'conflict') : c ? 'c' : 't', n = (v, w) => w ? `<ins class="${v}">${esc(w)}</ins>` : ''; return run([o.b && `<del class="${k}">${esc(o.b)}</del>`, ...(k === 'both' ? [n('both', o.c)] : [c && n('c', o.c), t && n('t', o.t)])]); });
}
// What is not agreed stands in square brackets, as in a negotiating text: "[30] [45] [60] days". [–] means one side wants no text.
function bracket(x) {
  if (agreed(x.id) || !kind(x)) return esc(res(x) ?? '');
  const br = w => `<span class="br">[${esc(w) || '–'}]</span>`, m = S.dec[x.id];
  if (m && res(x) !== x.b) return wrap(x, { m: res(x) }, o => br(o.m));
  return wrap(x, sides(x), o => m ? br(o.b) : [...new Set([o.b, o.c, o.t])].filter(w => w || o.b).map(br).join(' '));
}
// The words that change, for labels and buttons.
function bit(id, v, raw) {
  if (id === 'move') return (v === 'm' ? S.dec.move : v) === 'c' ? L('After Access to data', 'Après « Access to data »') : L('After Contributions', 'Après « Contributions »');
  const x = B(id); if (ver(x, v) == null) return x.b == null ? L('Leave out', 'Ne pas ajouter') : L('Delete it', 'La supprimer');
  const isB = ver(x, v) === x.b, o = isB ? (ver(x, 'c') !== x.b ? ver(x, 'c') : ver(x, 't')) : x.b; if (o == null) return isB ? L('Keep it', 'La conserver') : L('Add it', 'L’ajouter');
  const d = diff(o, ver(x, v)).filter(e => e[0] === '+').map(say).join(' … ');
  return d ? d + (!raw && /^[\d,]+$/.test(d) ? { pay: ' days', proof: ' working days', defect: ' days' }[id] || '' : '') : L('Without it', 'Sans cet ajout');
}
const optsOf = id => { const k = C(id).k; return ['b', ...(k === 'conflict' ? ['c', 't'] : k === 'both' ? ['c'] : [k]), ...(S.own[id] ? ['own'] : [])]; };
const cls = (id, v) => C(id).k === 'both' && v === 'c' ? 'both' : v;
const lab = (id, v) => names[cls(id, v)]();

/* ---------- icons and small parts ---------- */
const IC = {
  branch: '<circle cx="5" cy="4" r="2"/><circle cx="5" cy="14" r="2"/><circle cx="13" cy="6" r="2"/><path d="M5 6v6M13 8c0 3-8 1-8 4"/>', commit: '<circle cx="9" cy="9" r="3.2"/><path d="M1.5 9h4.3M12.200 9h4.300"/>', tag: '<path d="M2.500 9V3h6l7 7-6 6z"/><circle cx="6" cy="6.500" r=".8"/>',
  write: '<path d="M3 15l.8-3.500L12.500 2.800l2.700 2.700L6.500 14.200z"/>', track: '<path d="M3 4h12M3 9h5M11 9h4M3 14h9"/><path d="M7 9h5" stroke-width="2.600"/>', cols: '<rect x="2" y="3" width="14" height="12" rx="2"/><path d="M5.500 3v12M9 3v12M12.500 3v12"/>',
  flow: '<path d="M2 4c6 0 8 9 14 9M2 14c6 0 8-9 14-9"/>', lens: '<circle cx="8" cy="8" r="5"/><path d="M12 12l4 4"/>', tracks: '<path d="M2 4h6M10 4h6M2 9h3M7 9h9M2 14h9"/>', pos: '<path d="M2 5h14M2 13h14"/><circle cx="6" cy="5" r="2"/><circle cx="12" cy="13" r="2"/>',
  room: '<rect x="2" y="3" width="14" height="9.500" rx="1.500"/><path d="M9 12.500V16M6 16h6"/>', park: '<path d="M6 4v10M12 4v10"/>',
  hist: '<circle cx="9" cy="9" r="6.500"/><path d="M9 5v4l3 2"/>', prev: '<path d="M11 4L6 9l5 5"/>', next: '<path d="M7 4l5 5-5 5"/>', check: '<path d="M3.500 9.500l3.500 4 7.500-9"/>', warn: '<path d="M9 2.500L16.500 15h-15z"/><path d="M9 7v4M9 12.700v.6"/>', page: '<path d="M4 2h7l3 3v11H4z"/>', grip: '<path d="M4 7h10M4 11h10"/>',
};
const ic = k => `<svg class="ic" viewBox="0 0 18 18" aria-hidden="true">${IC[k]}</svg>`;
const btn = (a, h, c = '', x = '') => `<button type="button" data-a="${a}" class="${c}" ${x}>${h}</button>`;
const lights = '<span class="lights" aria-hidden="true"><i></i><i></i><i></i></span>';
const dot = k => `<i class="dot ${k}" aria-hidden="true"></i>`;
const VIEWS = () => [['write', L('Write', 'Rédiger'), 'write'], ['track', L('Tracked changes', 'Suivi'), 'track'], ['cols', L('Columns', 'Colonnes'), 'cols'], ['visual', DIR.visual(), DIR.icon], ['room', L('Room', 'Salle'), 'room'], ['history', L('History', 'Historique'), 'hist']];
const seg = (l, c, name, short) => `<div class="seg glass ${c}" role="group" aria-label="${name}">${l.map(([v, n, i]) => btn('view:' + v, (S.view === v ? '<span class="knob"></span>' : '') + `<span>${ic(i)}${short ? '' : n}</span>`, '', `aria-pressed="${S.view === v}" ${short ? `aria-label="${n}" title="${n}"` : ''}`)).join('')}</div>`;
// Four ways to read the text. The room and the history are places, so they sit apart.
const viewSeg = (c = '', full) => `<div class="segs">${seg(VIEWS().slice(0, 4), c, L('View', 'Vue'))}${seg(VIEWS().slice(4), c, L('Room and history', 'Salle et historique'), !full)}</div>`;
const nOpen = () => left().length, pending = () => pend().length;
const pts = n => L(`${n} open ${n === 1 ? 'point' : 'points'}`, `${n} ${n === 1 ? 'point ouvert' : 'points ouverts'}`);
const leftText = () => nOpen() ? L(`${nOpen()} of ${CH.length} points open`, `${pts(nOpen())} sur ${CH.length}`) : L('Every point settled', 'Tous les points sont réglés');
const state = () => pending() ? L(`${pending()} not committed`, `${pending()} sans commit`) : L('Up to date', 'À jour');
const commitBtn = (c = '') => btn('sheet:commit', ic('commit') + L('Commit', 'Valider'), 'prime ' + c);
const choices = id => newer(id) + `<div class="choices" role="group" aria-label="${WHAT[id]()}">${optsOf(id).map(v => btn(`pick:${id}:${v}`, `<small>${dot(cls(id, v))}${lab(id, v)}</small><b>${bit(id, v)}</b>`, cls(id, v), `aria-pressed="${S.dec[id] === v && !(v !== 'own' && moved(id))}"`)).join('')}</div>`;
const parkBtn = id => `<span class="acts">${btn('origin:' + id, ic('hist') + L('Origin', 'Origine'), 'plain')}${parkOnly(id)}</span>`;
// Proposing a wording and recording that the room accepts it are two separate steps.
const parkOnly = id => agreed(id) ? btn('reopen:' + id, L('Reopen', 'Rouvrir'), 'plain') : S.dec[id] ? btn('note:agree:' + id, ic('check') + L('Record agreement', 'Acter l’accord'), 'plain go2') : btn(S.park[id] ? 'unpark:' + id : 'note:park:' + id, ic('park') + (S.park[id] ? L('Reopen', 'Rouvrir') : L('Park', 'Réserver')), 'plain');
const newer = id => { const v = moved(id); return v ? `<div class="newer"><span>${L(`${names[v]()} now asks for`, `Nouvelle demande, ${names[v]()} :`)} <b>${bit(id, v)}</b>. ${L('The agreement still says', 'L’accord reste à')} <b>${bit(id, 'm')}</b>.</span>${btn('keep:' + id, L('Keep the agreement', 'Garder l’accord'), 'plain')}${btn('renew:' + id, L('Reopen the point', 'Rouvrir le point'), 'plain')}</div>` : ''; };
const nav = () => `<div class="nav">${btn('step:-1', ic('prev'), 'round', `aria-label="${L('Previous point', 'Point précédent')}"`)}${btn('step:1', ic('next'), 'round', `aria-label="${L('Next point', 'Point suivant')}"`)}</div>`;
const decider = () => { const c = C(S.sel); return `<div class="decider glass" id="decider"><div class="what"><b>${WHAT[c.id]()}</b><small>Article ${artOf(c.sec)}. ${stName(c.id)}</small></div>${choices(c.id)}${parkBtn(c.id)}${nav()}</div>`; };
const mk = (id, h) => `<span class="mk ${S.sel === id ? 'on' : ''}" data-m="${id}" data-a="sel:${id}" role="button" tabindex="0" ${S.sel === id ? 'data-cur' : ''}>${h}</span>`;
const gend = () => $$('.gwrap').forEach(e => e.scrollLeft = e.scrollWidth); // open the history on the present

// The document. f(block) gives a block's HTML; an empty string leaves it out.
function doc(f, { moves = false, table = true } = {}) {
  const at = S.dec.move === 'c', pend = moves && !S.dec.move;
  return `<h1>${TITLE}</h1>` + order(at).map(s => {
    const rows = inSec(s).map(x => [x, f(x)]).filter(r => r[1] !== '');
    const body = s === 'prices' ? `<table><tr><th>Parties</th><th>Yearly amount (€)</th></tr>${rows.map(([x, h]) => `<tr data-b="${x.id}"><td>${x.b == null && kind(x) && !S.dec[x.id] && moves ? `<ins class="c">${x.row}</ins>` : x.row}</td><td>${h}</td></tr>`).join('')}</table>` : rows.map(([x, h]) => `<p data-b="${x.id}">${h}</p>`).join('');
    return `<section data-s="${s}"><h2>Article ${artOf(s)}. ${secName(s)}${s === 'payment' && pend ? ' ' + mk('move', `<ins class="c mv">${L('Council moves this below Access to data', 'Le Conseil déplace cet article sous « Access to data »')}</ins>`) : ''}</h2>${body}</section>` + (s === 'delivery' && pend ? `<div class="land">${L('Due dates would land here', '« Due dates » viendrait ici')}</div>` : '');
  }).join('');
}
// Settled text can be typed over. Open points keep their brackets and are settled by choosing, not by typing.
// Only the words of a clause can be typed over: titles and row names are fixed in this mockup.
const typed = (x, h) => `<span class="ty" contenteditable="true" spellcheck="false" role="textbox" aria-label="Article ${artOf(x.sec)}" data-ed="${x.id}">${h}</span>`;
const cleanDoc = () => doc(x => { const h = bracket(x); return !h ? '' : kind(x) && !agreed(x.id) ? mk(x.id, h) : typed(x, h); });
const trackDoc = () => doc(x => { const h = tracked(x); return h && kind(x) ? mk(x.id, h) : h; }, { moves: true });
// Reading an older commit, or comparing it with the text as it stands now.
const HIST = {};
function withSnap(h, f) { const k = ['dec', 'own', 'edit', 'pos', 'none', 'ok', 'val', 'park', 'why', 'ack'], keep = k.map(n => S[n]); k.forEach(n => S[n] = h[n] || {}); S.none = h.none; S.ok = h.ok || S.dec; try { return f(); } finally { k.forEach((n, i) => S[n] = keep[i]); } }
const asText = h => h.replace(/<[^>]*>/g, '').replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"');
const textAt = (x, h) => withSnap(h, () => h.side ? ver(x, h.side) ?? '' : asText(bracket(x)));
function writePage() {
  const id = S.at || S.cmp, c = id && GIT().find(k => k.id === id), h = id && HIST[id];
  const bar = id ? `<div class="banner">${ic(S.at ? 'hist' : 'track')}<span><b>${esc(c.m)}</b>, ${L(...c.d)}. ${S.at ? L('Read only.', 'Lecture seule.') : L('Changes from this commit to today.', 'Changements entre ce commit et aujourd’hui.')}</span>${S.at ? btn('cmp:' + id, L('Compare with today', 'Comparer avec aujourd’hui'), 'plain') : ''}${btn('sheet:branch', L('New branch from here', 'Nouvelle branche d’ici'), 'plain')}${btn('today:', L('Back to today', 'Revenir à aujourd’hui'), 'plain')}</div>` : '';
  const body = S.at ? withSnap(h, () => doc(x => h.side ? (ver(x, h.side) == null ? mine(x, h.side) : mine(x, h.side)) : bracket(x))) : S.cmp ? doc(x => { const a = textAt(x, h), b = asText(bracket(x)); return a === b ? esc(b) : run(diff(a || null, b || null).map(d => d[0] === '=' ? say(d) : d[0] === '+' ? `<ins class="own">${say(d)}</ins>` : `<del class="own">${say(d)}</del>`)); }) : cleanDoc();
  return bar + `<article class="paper doc" aria-label="${TITLE}">${body}</article>`;
}

/* ---------- session, room ---------- */
// The working copy against the last commit, value by value. This list becomes the next commit.
const FIELDS = ['dec', 'ok', 'val', 'own', 'edit', 'park', 'why', 'pos', 'ack', 'when', 'base', 'skip', 'inc'], SAVED = ['dec', 'ok', 'val', 'edit', 'park', 'why', 'pos', 'ack'];
const COPY = o => JSON.parse(JSON.stringify(o ?? {})), snap = () => Object.fromEntries(SAVED.map(f => [f, COPY(S[f])]));
const print = (id, h) => withSnap(h, () => { const x = B(id); return JSON.stringify([S.dec[id], S.ok[id], S.park[id], S.why[id], S.ack[id], C(id).x ? [res(x), ver(x, 'c'), ver(x, 't')] : 0]); });
const pend = () => { const now = snap(), ed = Object.keys({ ...S.edit, ...S.base.edit }).filter(k => S.edit[k] !== S.base.edit[k]); return [...CH.filter(c => print(c.id, now) !== print(c.id, S.base)).map(c => c.id), ...ed.map(k => 'e-' + k)]; };
const told = id => { if (id.startsWith('e-')) { const x = B(id.slice(2)); return [L('Edited in Article', 'Modifié à l’article') + ' ' + artOf(x.sec), mine(x, 'own') || L('Back to the proposal', 'Retour à la proposition')]; }
  const w = S.why[id] ? `. ${S.why[id]}` : ''; return [WHAT[id](), S.dec[id] ? `${stName(id)}, ${lab(id, S.dec[id])}: ${bit(id, 'm')}${esc(w)}` : S.park[id] ? stName(id) + esc(w) : S.base.dec[id] ? L('Reopened', 'Rouvert') : S.base.park[id] ? L('No longer parked', 'N’est plus réservé') : L('New position from the Council', 'Nouvelle position du Conseil') + ': ' + bit(id, 'c')]; };
const session = () => { const p = pend(); return `<div class="sess"><h3>${L('Not committed yet', 'Pas encore validé')}</h3>${p.map(id => { const [a, b] = told(id); return btn(id.startsWith('e-') ? 'origin:' + id.slice(2) : 'sel:' + id, `<b>${a}</b><small>${b}</small>`, 'li'); }).join('') || `<p class="none">${S.made.length ? L('Everything is committed.', 'Tout est validé.') : L('What you change is kept here until you commit it.', 'Vos changements restent ici jusqu’au commit.')}</p>`}
  <h3>${L('Not agreed yet', 'Sans accord')}</h3>${left().map(c => btn('sel:' + c.id, `<b>${WHAT[c.id]()}</b><small>Article ${artOf(c.sec)}. ${stName(c.id)}</small>`, 'li', S.sel === c.id ? 'aria-current="true"' : '')).join('') || `<p class="none">${L('Nothing left to settle.', 'Plus rien à régler.')}</p>`}</div>`; };
function screen(sel = S.sel) {
  const c = C(sel), x = c.x;
  const line = v => `<div class="pos"><span>${dot(cls(c.id, v))}${lab(c.id, v)}</span><p>${x ? (ver(x, v) == null ? `<em>${L('No text', 'Aucun texte')}</em>` : mine(x, v)) : bit('move', v)}</p></div>`;
  return `<header><b>Article ${artOf(c.sec)}. ${secName(c.sec)}</b><span class="st ${status(c.id)}">${stName(c.id)}</span></header><div class="big doc" data-live>${x ? (x.row ? `${x.row}: ` : '') + (S.dec[x.id] ? mine(x, 'm', false) || `<del class="${cls(x.id, S.dec[x.id])}">${esc(x.b)}</del>` : tracked(x)) : S.dec.move ? bit('move', 'm') : `<span class="br">[${bit('move', 'b')}]</span> <span class="br">[${bit('move', 'c')}]</span>`}</div><div class="poss">${optsOf(c.id).filter(v => v !== 'own').map(line).join('')}</div>`;
}
// The room sees a published copy. Nothing the operator does reaches it until they show it.
const onAir = () => withSnap(S.tv.h, () => screen(S.tv.sel));
const sameTv = () => onAir() === screen();
const room = () => { const c = C(S.sel); return `<div class="room"><div class="cast"><section><p>${L('In the room now', 'Projeté en salle')}</p><div class="tv">${onAir()}</div></section><section class="next"><p>${L('Your draft, not shown', 'Votre brouillon, non projeté')}</p><div class="tv" id="draft">${screen()}</div>${showBtn()}</section></div>
  <div class="ops glass"><div class="priv"><h3>${L('Only you see this', 'Visible par vous seul')}</h3><p>${NOTES[c.id] || L('No private note on this point.', 'Aucune note privée sur ce point.')}</p></div>
  <div class="edit">${wording(c)}${choices(c.id)}</div><div class="go"><span id="acts">${parkBtn(c.id)}</span>${nav()}</div></div></div>`; };
const showBtn = () => btn('show:', ic('room') + (sameTv() ? L('Shown in the room', 'Projeté en salle') : L('Show this to the room', 'Projeter en salle')), 'prime', `id="show" ${sameTv() ? 'disabled' : ''}`);
const wording = c => c.x ? `<label for="own">${L('Try a wording', 'Essayer un texte')}</label><input id="own" data-own="${c.id}" value="${esc(S.dec[c.id] ? res(c.x) ?? '' : S.own[c.id] ?? c.x.b ?? ver(c.x, 'c') ?? '')}">` : '';

/* ---------- commit graph ---------- */
const wasNote = (c, v) => c.x?.num?.was[v] ? `<span class="was">${L('was ', 'avant : ')}${c.x.num.was[v].toLocaleString('en-GB')}</span>` : '';
const LANES = () => ['main', 'council', 'assembly', 'compromise', 'chair-idea', ...S.extra];
const D = (n, en, fr) => [`${n} ${en}`, `${n} ${fr}`], TODAY = D(17, 'Mar', 'mars');
const OLD = { proof: { c: REP(30) }, price: { t: '75,000' }, pay: { c: DUE(40), t: DUE(80) } }, S1 = { contact: 'c', repair: 'c' };
const IDEA = 'Contributions are due in two equal parts, within 30 and 90 days of the call for funds.';
const IDEA1 = { pos: OLD, dec: { ...S1, pay: 'own' }, ok: { contact: 1, repair: 1 }, val: { pay: IDEA }, why: { contact: S.why.contact } };
const BASE = [
  { id: '4e1a9c2', l: 0, p: [], m: 'Proposal by the secretariat', d: D(3, 'Feb', 'févr.'), who: 'Secretariat', tag: 'proposal', h: { none: 1 } },
  { id: 'a90c3be', l: 1, p: ['4e1a9c2'], m: 'Council mandate', d: D(20, 'Feb', 'févr.'), who: 'Council', by: 'Iris Blanc', file: 'mandate-council.docx', h: { side: 'c', pos: OLD, dec: { move: 'c' } } },
  { id: 'e3f6128', l: 2, p: ['4e1a9c2'], m: 'Assembly amendments', d: D(24, 'Feb', 'févr.'), who: 'Assembly', by: 'Iris Blanc', file: 'amendments-assembly.odt', h: { side: 't', pos: OLD } },
  { id: 'c52d810', l: 3, p: ['4e1a9c2', 'a90c3be', 'e3f6128'], m: 'Open the negotiation', d: D(2, 'Mar', 'mars'), who: 'Iris Blanc', h: { pos: OLD } },
  { id: '9b03f7d', l: 3, p: ['c52d810'], m: 'Session 1', d: D(3, 'Mar', 'mars'), who: 'Iris Blanc', tag: 'session-1', h: { pos: OLD, dec: S1, why: { contact: S.why.contact } } },
  { id: '1f7ab36', l: 4, p: ['9b03f7d'], m: 'What if payments were split', d: D(5, 'Mar', 'mars'), who: 'Iris Blanc', h: IDEA1 },
  { id: '77e0d4a', l: 1, p: ['a90c3be'], m: 'Council mandate, revised', d: D(9, 'Mar', 'mars'), who: 'Council', by: 'Iris Blanc', file: 'mandate-council-rev1.docx', h: { side: 'c', dec: { move: 'c' } } },
  { id: '58c2b0d', l: 2, p: ['e3f6128'], m: 'Assembly, stated in session 2', d: D(10, 'Mar', 'mars'), who: 'Assembly', by: 'Iris Blanc', h: { side: 't' } },
  { id: 'd4418fe', l: 3, p: ['9b03f7d', '77e0d4a', '58c2b0d'], m: 'Session 2', d: D(10, 'Mar', 'mars'), who: 'Iris Blanc', tag: 'session-2', h: { dec: { ...S1, price: 't' }, park: { silence: 1 }, why: COPY(S.why) } },
];
const lane = b => LANES().indexOf(b), all = () => [...BASE, ...S.made];
const tip = b => all().filter(c => c.l === lane(b)).at(-1) || all().find(c => c.id === S.from?.[b]);
const openOf = h => withSnap(h, nOpen);
const fresh = () => S.cur === 'compromise' && !S.made.some(c => c.l === 3);
const GIT = () => { const a = all(); a.forEach(c => { HIST[c.id] = c.h; if (c.l > 2) c.open = openOf(c.h); }); if (pending() || fresh() || tip(S.cur).l !== lane(S.cur)) a.push({ id: 'now', sha: '', l: lane(S.cur), p: [tip(S.cur).id, ...S.inc.map(i => i.id)], m: fresh() ? L('Session 3, in progress', 'Session 3, en cours') : L('Working copy', 'Copie de travail'), d: TODAY, who: 'Iris Blanc', live: 1, open: nOpen() }); return a; };
const LC = { 0: 'b', 1: 'c', 2: 't', 3: 'own' }, lc = l => LC[l] || 'side';
function graph(across) {
  const g = GIT(), K = LANES().length - 1, n = g.length, gx = across ? 1 : 0, U = across ? 148 : 57, V = across ? 98 : 27, P = across ? 150 : 26, Q = across ? 44 : 36;
  const at = i => gx ? [P + i * U, Q + g[i].l * V] : [P + g[i].l * V, Q + (n - 1 - i) * U], w = gx ? P + (n - 1) * U + 80 : P + K * V + 22, h = gx ? Q + K * V + 96 : Q + (n - 1) * U + 40;
  const lines = g.flatMap((c, i) => c.p.map(p => { const j = g.findIndex(k => k.id === p), [x1, y1] = at(j), [x2, y2] = at(i), l = g[j].l || c.l;
    // Run along the parent's lane, then turn in the gap just before the child, where there is never a label.
    const k = 9, m = gx ? x2 - U / 2 : y2 + 30, sy = y2 > y1 ? k : -k, sx = x2 > x1 ? k : -k;
    const d = c.l === g[j].l ? `M${x1} ${y1}L${x2} ${y2}` : gx ? `M${x1} ${y1}H${m - k}Q${m} ${y1} ${m} ${y1 + sy}V${y2 - sy}Q${m} ${y2} ${m + k} ${y2}H${x2}` : `M${x1} ${y1}V${m + k}Q${x1} ${m} ${x1 + sx} ${m}H${x2 - sx}Q${x2} ${m} ${x2} ${m - k}V${y2}`;
    return `<path d="${d}" class="${lc(l)}" ${c.live ? 'stroke-dasharray="5 6"' : ''}/>`; }));
  const lbl = (c, i) => { const [x, y] = at(i); return `<button type="button" class="cm ${gx ? 'x' : 'y'}" data-a="cm:${c.id}" aria-pressed="${S.cm === c.id}" style="${gx ? `left:${x - 66}px;top:${y + 14}px` : `left:${w}px;top:${y - 25}px`}"><b>${esc(c.m)}</b><small>${L(...c.d)}${c.open != null ? `, ${L(c.open + ' open', c.open + ' ouverts')}` : ''}${c.tag ? ` <span class="tag">${ic('tag')}${c.tag}</span>` : ''}</small></button>`; };
  return `<div class="graph ${gx ? 'x' : 'y'}" style="height:${h}px;${gx ? `width:${w}px` : ''}"><svg width="${w}" height="${h}" aria-hidden="true">${lines.join('')}${g.map((c, i) => `<circle cx="${at(i)[0]}" cy="${at(i)[1]}" r="${S.cm === c.id ? 9 : 7}" class="${lc(c.l)} ${c.live ? 'open' : ''}"/>`).join('')}</svg>${gx ? LANES().map((l, i) => `<span class="lane ${lc(i)}" style="top:${Q + i * V - 12}px">${l}</span>`).join('') : ''}${g.map(lbl).join('')}</div>`;
}
function commitInfo() {
  const c = GIT().find(k => k.id === S.cm) || GIT().at(-1), sha = c.sha ?? c.id;
  return `<div class="cinfo"><h3>${esc(c.m)}</h3><dl><dt>${L('Branch', 'Branche')}</dt><dd>${dot(lc(c.l))}${LANES()[c.l]}</dd><dt>${L('Author', 'Auteur')}</dt><dd>${c.who}</dd>${c.by ? `<dt>${L('Committed by', 'Validé par')}</dt><dd>${c.by}</dd>` : ''}${c.file ? `<dt>${L('From file', 'Fichier reçu')}</dt><dd>${c.file}</dd>` : ''}${c.open != null ? `<dt>${L('Open points', 'Points ouverts')}</dt><dd>${c.open}</dd>` : ''}<dt>Commit</dt><dd>${sha || L('None yet', 'Pas encore créé')}</dd><dt>${c.p.length > 1 ? L('Parents', 'Parents') : L('Parent', 'Parent')}</dt><dd>${c.p.join(', ') || L('None, first commit', 'Aucun, premier commit')}</dd></dl>
  ${c.live ? btn('view:cols', L('Back to the session', 'Revenir à la session'), 'prime') : `<div class="stack">${btn('at:' + c.id, ic('page') + L('Read this commit', 'Lire ce commit'), 'plain')}${btn('cmp:' + c.id, ic('track') + L('Compare with today', 'Comparer avec aujourd’hui'), 'plain')}${btn('sheet:branch', ic('branch') + L('New branch from here', 'Nouvelle branche d’ici'), 'plain')}</div>`}</div>`;
}
const field = (id, l, v) => `<label for="${id}">${l}</label><input id="${id}" value="${esc(v)}">`;
const ask = (t, l, p, k, v) => [t, `<div class="moved"><b>${WHAT[S.org]()}</b><p>${k === 'agree' ? (S.org === 'move' ? bit('move', 'm') : mine(B(S.org), 'm') || L('No text', 'Aucun texte')) : S.org === 'move' ? `${bit('move', 'b')} / ${bit('move', 'c')}` : bracket(B(S.org))}</p></div>${field('why', l, v)}<p style="margin-top:10px"><small>${p}</small></p>`, btn(k + ':' + S.org, t, 'prime')];
const counted = () => { const n = openOf(candidate()), i = S.inc.length && !S.inc[0].pts.some(p => S.skip[p]); return L(`${pts(n)} will be kept in this commit, with every position.`, `${pts(n)} dans ce commit, avec toutes les positions.`) + (i ? ' ' + L('It also takes in the Council’s second revision, so it has two parents.', 'Il intègre aussi la deuxième révision du Conseil : il a donc deux parents.') : ''); };
const candidate = () => { const h = COPY(S.base); pend().forEach(i => { if (S.skip[i]) return; const e = i.startsWith('e-'), id = e ? i.slice(2) : i; (e ? ['edit'] : SAVED.filter(f => f !== 'edit')).forEach(f => id in S[f] ? h[f][id] = COPY2(S[f][id]) : delete h[f][id]); }); return h; };
const COPY2 = v => JSON.parse(JSON.stringify(v));
const SHEETS = {
  // Staging: everything goes in unless it is unticked. The preview and the commit are built from the same object.
  commit: () => {
    const items = pend(), n = items.filter(i => !S.skip[i]).length;
    return [L(`Commit to ${S.cur}`, `Valider sur ${S.cur}`), !items.length ? `<p>${L('Nothing has changed since the last commit.', 'Rien n’a changé depuis le dernier commit.')}</p>` : `<p id="cnt">${counted()}</p><div class="pickl">${items.map(id => { const [a, b] = told(id); return `<label><input type="checkbox" data-skip="${id}" ${S.skip[id] ? '' : 'checked'}><span><b>${a}</b><small>${b}</small></span></label>`; }).join('')}</div>${field('msg', L('Message', 'Message'), fresh() ? 'Session 3' : '')}`, items.length ? btn('commit:', L(`Commit ${n}`, `Valider ${n}`), 'prime', n ? '' : 'disabled') : ''];
  },
  agree: () => ask(L('Record agreement', 'Acter l’accord'), L('Reason or condition (optional)', 'Raison ou condition (facultatif)'), L('Reopening the point later keeps this record.', 'Rouvrir le point plus tard conservera cette trace.'), 'agree', S.why[S.org] || ''),
  park: () => ask(L('Park this point', 'Réserver ce point'), L('Waiting for', 'En attente de'), L('It stays open, and in brackets, until you reopen it.', 'Il reste ouvert, entre crochets, jusqu’à sa reprise.'), 'park', S.why[S.org] || ''),
  branch: () => { const f = GIT().find(c => c.id === (S.at || S.cmp || S.cm)), c = !f || f.live ? tip(S.cur) : f; return [L('New branch', 'Nouvelle branche'), `<p>${L('Starts from', 'Part de')} <b>${esc(c.m)}</b>. ${L('Try something without touching the other branches.', 'Essayez une idée sans toucher aux autres branches.')}</p>${field('bname', L('Name', 'Nom'), 'friday-package')}`, btn('branch:' + c.id, L('Create and switch', 'Créer et basculer'), 'prime')]; },
  import: () => { const now = i => B(i), p = (i, v) => withSnap({}, () => mine(now(i), v)); return ['mandate-council-rev2.docx', `<p>${dot('c')}${L('Goes on <b>council</b>, after “Council mandate, revised”. Two clauses differ from that file.', 'Ira sur <b>council</b>, après « Council mandate, revised ». Deux clauses changent.')}</p><div class="moved"><b>${WHAT.proof()}</b><p>${REP('<del class="c">20</del> <ins class="c">15</ins>')}</p><b>${WHAT.defect()}</b><p>${ANS('<del class="c">15</del> <ins class="c">30</ins>')}</p><small>${L('The Assembly also asks for 30. That is a match, not an agreement: you still have to record one. Points already agreed stay as they are.', 'L’Assemblée demande aussi 30. Les textes concordent, mais l’accord reste à acter. Les points déjà acquis ne changent pas.')}</small></div>`, btn('import:', L('Commit to council', 'Valider sur council'), 'prime')]; },
  // Blame for one clause. First the commits this text descends from, then the same clause on other branches.
  origin: () => { const id = S.org, x = B(id), a = all(), mineIds = new Set(), walk = i => { if (mineIds.has(i)) return; mineIds.add(i); a.find(c => c.id === i)?.p.forEach(walk); }; walk(tip(S.cur).id); S.inc.forEach(i => walk(i.id));
    const seen = c => withSnap(c.h, () => { const d = c.l > 2 && S.dec[id]; return { d, txt: x ? (c.h.side ? mine(x, c.h.side) : d ? mine(x, 'm') || L('No text', 'Aucun texte') : bracket(x)) || L('No text', 'Aucun texte') : c.h.none ? bit('move', 'b') : c.h.side ? bit('move', c.h.side === 'c' ? 'c' : 'b') : d ? bit('move', 'm') : `[${bit('move', 'b')}] [${bit('move', 'c')}]`, note: d ? `${stName(id)}, ${lab(id, d)}` : S.park[id] ? stName(id) : '', why: S.why[id] || '' }; });
    const rows = [], byId = {}; a.forEach(c => { const v = seen(c), k = JSON.stringify(v); byId[c.id] = k; if (byId[c.p[0]] !== k) rows.unshift([c, v]); });
    const li = ([c, v]) => `<li class="${lc(c.l)}"><small>${L(...c.d)}, ${LANES()[c.l]}, ${c.who}</small>${btn('cm:' + c.id, esc(c.m), 'lnk')}<p>${v.txt}</p>${v.note ? `<small>${v.note}${v.why ? '. ' + esc(v.why) : ''}</small>` : ''}</li>`, here = rows.filter(q => mineIds.has(q[0].id)), rest = rows.filter(q => !mineIds.has(q[0].id));
    return [WHAT[id] ? WHAT[id]() : `Article ${artOf(x.sec)}`, `<div class="orgs"><p>${L(`Commits behind the text on <b>${S.cur}</b>.`, `Les commits à l’origine du texte sur <b>${S.cur}</b>.`)}</p><ol class="org">${here.map(li).join('')}</ol>${rest.length ? `<p>${L('Also proposed on other branches. Not part of this text.', 'Aussi proposé sur d’autres branches. Hors de ce texte.')}</p><ol class="org">${rest.map(li).join('')}</ol>` : ''}</div>`, '']; },
};
function sheet() {
  if (!S.sheet) return '';
  const [t, body, go] = SHEETS[S.sheet]();
  return `<div class="veil" data-a="sheet:"></div><div class="sheet glass" role="dialog" aria-modal="true" aria-labelledby="sh"><h2 id="sh">${t}</h2>${body}<div class="do">${btn('sheet:', go ? L('Cancel', 'Annuler') : L('Close', 'Fermer'), 'plain')}${go}</div></div>`;
}

/* ---------- menu bar, branch menu, notification ---------- */
const branchItems = () => [...['compromise', 'chair-idea', ...S.extra].map(b => [b, 'switch:' + b, '', S.cur === b, 'branch']), 0, ['main', 'at:4e1a9c2', '', false, 'page'], ['council', 'at:' + tip('council').id, '', false, 'page'], ['assembly', 'at:' + tip('assembly').id, '', false, 'page'], 0, [L('New Branch…', 'Nouvelle branche…'), 'sheet:branch', '⇧⌘B']];
const MENUS = () => ({
  File: [L('File', 'Fichier'), [[L('Open…', 'Ouvrir…'), '', '⌘O'], [L('Import a Returned File…', 'Importer un fichier reçu…'), 'sheet:import', '⇧⌘I', 0, 0, !S.mail], 0, [L('Export Clean Text…', 'Exporter le texte net…'), '', '', 0, 0, nOpen() > 0], [L('Export with Brackets…', 'Exporter avec crochets…'), '', '⌘E'], [L('Export Column Table…', 'Exporter le tableau en colonnes…'), ''], 0, [L('Share…', 'Partager…'), '']]],
  Format: [L('Format', 'Format'), [[L('Bold', 'Gras'), '', '⌘B'], [L('Italic', 'Italique'), '', '⌘I'], 0, [L('Insert Article', 'Insérer un article'), '', '⌃⌘A'], [L('Put in Brackets', 'Mettre entre crochets'), '', '⌥⌘['], [L('Add Comment', 'Ajouter un commentaire'), '', '⌥⌘M']]],
  View: [L('View', 'Présentation'), VIEWS().map(([v, n], i) => [n, 'view:' + v, '⌘' + (i + 1), S.view === v]).concat([0, [L('Session Panel', 'Panneau de session'), 'side:', '⌥⌘S', !!S.side]])],
  Branch: [L('Branch', 'Branche'), branchItems()],
  Session: [L('Session', 'Session'), [[L('Commit…', 'Valider…'), 'sheet:commit', '⌘↩'], 0, [L('Next Point', 'Point suivant'), 'step:1', '⌥↓'], [L('Previous Point', 'Point précédent'), 'step:-1', '⌥↑'], [L('Record Agreement…', 'Acter l’accord…'), 'note:agree:' + S.sel, '⌥⌘A', 0, 0, !S.dec[S.sel] || agreed(S.sel)], [L('Park Point…', 'Réserver le point…'), 'note:park:' + S.sel, '⌥⌘P', 0, 0, !!(S.dec[S.sel] || S.park[S.sel])], [L('Origin of This Clause', 'Origine de la clause'), 'origin:' + S.sel, '⌥⌘O'], 0, [L('Show Point to the Room', 'Projeter le point en salle'), 'show:', '⇧⌘↩']]],
});
const menu = items => `<div class="menu glass" role="menu">${items.map(i => i ? `<button type="button" role="menuitem" data-a="${i[1] || 'idle:'}" ${i[5] ? 'disabled' : ''}><span class="ck">${i[3] ? ic('check') : ''}</span>${i[4] ? ic(i[4]) : ''}<span>${i[0]}</span><kbd>${i[2] || ''}</kbd></button>` : '<hr>').join('')}</div>`;
const menubar = () => `<div class="mbar"><b>DocGit</b>${Object.entries(MENUS()).map(([k, [n, i]]) => `<span class="mi">${btn('menu:' + k, n, '', `aria-haspopup="menu" aria-expanded="${S.menu === k}"`)}${S.menu === k ? menu(i) : ''}</span>`).join('')}<time>${L('Tue 17 Mar', 'Mar. 17 mars')} 10:42</time></div>`;
const branchBtn = (c = 'glass') => `<span class="mi">${btn('menu:br', ic('branch') + `<b>${S.cur}</b><small data-state>${state()}</small>`, 'bbtn ' + c, `aria-haspopup="menu" aria-expanded="${S.menu === 'br'}"`)}${S.menu === 'br' ? menu(branchItems()) : ''}</span>`;
const mail = () => S.mail && S.view === 'write' && !S.at && !S.cmp ? `<div class="noti glass" role="status"><i>${ic('branch')}</i><span><b>${L('The Council sent a new file', 'Nouveau fichier du Conseil')}</b><small>mandate-council-rev2.docx</small></span>${btn('sheet:import', L('Review', 'Examiner'), 'plain')}${btn('dismiss:', '×', 'round', `aria-label="${L('Dismiss', 'Ignorer')}"`)}</div>` : '';

/* ---------- drawing and actions ---------- */
const DIRS = [['a-folio.html', 'A. Folio'], ['b-lens.html', 'B. Lens'], ['c-tracks.html', 'C. Tracks'], ['d-positions.html', 'D. Positions']];
const hash = () => `${S.view}-${S.lang}${S.look ? '-' + S.look : ''}`;
function draw() {
  CH.forEach(c => { if (c.x) c.k = kind(c.x) || c.k; });
  const root = document.documentElement, was = {}, scroll = $$('[data-scroll]').map(e => e.scrollTop), prev = document.body.dataset.v, keep = document.activeElement?.dataset?.a;
  $$('[data-flip]').forEach(e => was[e.dataset.flip] = e.getBoundingClientRect());
  root.lang = S.lang; S.look ? root.dataset.theme = S.look : delete root.dataset.theme; root.style.setProperty('--g', S.glass + '%');
  const here = location.pathname.split('/').pop(), two = (k, o) => `<span class="pair">${o.map(([v, n]) => btn(`${k}:${v}`, n, '', `aria-pressed="${S[k] === v}"`)).join('')}</span>`;
  document.body.innerHTML = `<header class="frame"><a href="index.html#${S.lang}">${L('Overview', 'Vue d’ensemble')}</a><nav aria-label="${L('Directions', 'Pistes')}">${DIRS.map(d => `<a href="${d[0]}#${hash()}" ${here === d[0] ? 'aria-current="page"' : ''}>${d[1]}</a>`).join('')}</nav>
    <label class="gl">${L('Glass', 'Verre')} <input type="range" id="glass" min="12" max="90" value="${S.glass}" aria-label="${L('Glass, from clear to tinted', 'Verre, de clair à teinté')}"></label>${two('look', [['', 'Auto'], ['light', L('Light', 'Clair')], ['dark', L('Dark', 'Sombre')]])}${two('lang', [['en', 'English'], ['fr', 'Français']])}</header>
    <main class="desk ${DIR.key}">${menubar()}<section class="win v-${S.view}" aria-label="DocGit">${view()}${sheet()}</section>${mail()}</main>`;
  document.body.dataset.v = S.view;
  if (prev === S.view) $$('[data-scroll]').forEach((e, i) => e.scrollTop = scroll[i] || 0);
  if (keep) $(`[data-a="${CSS.escape(keep)}"]`)?.focus({ preventScroll: true });
  window.after?.();
  if (!matchMedia('(prefers-reduced-motion: reduce)').matches) $$('[data-flip]').forEach(e => { const a = was[e.dataset.flip], z = e.getBoundingClientRect(); if (a && a.width && (Math.abs(a.left - z.left) + Math.abs(a.top - z.top) > 2)) e.animate([{ transform: `translate(${a.left - z.left}px,${a.top - z.top}px)` }, { transform: 'none' }], { duration: 320, easing: 'cubic-bezier(.2,.9,.25,1)' }); });
}
const reveal = () => { const e = $('[data-cur]'); if (!e) return; const r = e.getBoundingClientRect(), s = (e.closest('[data-scroll]') || $('.win')).getBoundingClientRect(); if (r.top < s.top + 70 || r.bottom > s.bottom - 90) e.scrollIntoView({ block: 'center', behavior: 'instant' }); };
const WORK = { 'chair-idea': { ...COPY({ ...IDEA1, park: {}, edit: {}, ack: {} }), own: {}, when: {}, skip: {}, inc: [] } };
WORK['chair-idea'].base = COPY(Object.fromEntries(SAVED.map(f => [f, WORK['chair-idea'][f]]))); S.base = snap();
S.tv = { sel: 'pay', h: COPY(S.base) }; // session 3 opened on this point; only show: changes it
const choose = (id, v) => { S.dec[id] = v; if (id !== 'move') S.val[id] = v === 'own' ? S.own[id] : ver(B(id), v); [S.ok, S.park, S.ack, S.why].forEach(o => delete o[id]); };
const undo = id => ['dec', 'val', 'ok', 'ack', 'why'].forEach(f => delete S[f][id]);
const swap = b => { WORK[S.cur] = Object.fromEntries(FIELDS.map(f => [f, S[f]])); S.cur = b; Object.assign(S, WORK[b]); S.at = S.cmp = ''; };
const sha = () => Array.from({ length: 7 }, () => '0123456789abcdef'[Math.random() * 16 | 0]).join('');
const add = c => { c.id = sha(); S.made.push(c); S.cm = c.id; };
const ACT = {
  view: v => { S.view = v; S.at = S.cmp = ''; }, lang: v => { S.lang = v; }, look: v => { S.look = v; }, sel: v => { S.sel = v; }, idle: () => {}, dismiss: () => { S.mail = 0; },
  menu: v => { S.menu = v; }, sheet: v => { S.sheet = v; }, origin: v => { S.org = v; S.sheet = 'origin'; }, cm: v => { S.cm = v; S.view = 'history'; S.sheet = ''; },
  at: v => { S.at = v; S.cmp = ''; S.view = 'write'; }, cmp: v => { S.cmp = v; S.at = ''; S.view = 'write'; }, today: () => { S.at = S.cmp = ''; }, switch: b => { if (b !== S.cur) swap(b); else S.at = S.cmp = ''; if (S.view === 'history') S.cm = tip(b).id; },
  pick: v => { const [id, o] = v.split(':'); S.sel = id; S.dec[id] === o && !agreed(id) && !moved(id) ? undo(id) : choose(id, o); },
  note: v => { [S.sheet, S.org] = v.split(':'); S.sel = S.org; }, agree: id => { S.ok[id] = 1; S.why[id] = $('#why').value.trim(); S.sheet = ''; }, park: id => { undo(id); S.park[id] = 1; S.why[id] = $('#why').value.trim(); S.sheet = ''; },
  unpark: id => { S.sel = id; delete S.park[id]; delete S.why[id]; }, reopen: id => { S.sel = id; delete S.ok[id]; delete S.why[id]; }, renew: id => { S.sel = id; undo(id); }, keep: id => { S.sel = id; S.ack[id] = ver(B(id), S.dec[id]); },
  show: () => { S.tv = { sel: S.sel, h: snap() }; S.view = 'room'; }, side: () => { S.side = !S.side; }, only: v => { S.only = v; }, off: v => { S.off[v] = !S.off[v]; },
  step: d => { const i = CH.findIndex(c => c.id === S.sel); S.sel = CH[(i + +d + CH.length) % CH.length].id; },
  commit: () => { // what is unticked stays in the working copy
    const h = candidate(), m = $('#msg').value || L('No message', 'Sans message'), take = S.inc.filter(i => !i.pts.some(p => S.skip[p]));
    add({ l: lane(S.cur), p: [tip(S.cur).id, ...take.map(i => i.id)], m, d: TODAY, who: 'Iris Blanc', h }); S.base = COPY(h); S.inc = S.inc.filter(i => !take.includes(i)); S.skip = {}; S.sheet = ''; S.view = 'history';
  },
  branch: id => { // the new branch starts from the whole state of that commit, positions included
    let n = $('#bname').value.trim().toLowerCase().replace(/[^\p{L}\d]+/gu, '-').replace(/^-|-$/g, '') || 'idea'; while (LANES().includes(n)) n += '-2';
    const h = all().find(c => c.id === id).h, base = Object.fromEntries(SAVED.map(f => [f, COPY(h[f])])); if (!h.ok) base.ok = Object.fromEntries(Object.keys(base.dec).map(k => [k, 1]));
    if (h.side) withSnap(h, () => CH.forEach(c => { if (c.x && ver(c.x, h.side) !== c.x.b) { base.dec[c.id] = h.side; base.val[c.id] = ver(c.x, h.side); } })); if (h.side || h.none) base.ok = {};
    S.extra.push(n); S.from[n] = id; WORK[n] = { ...COPY(base), base, own: {}, when: {}, skip: {}, inc: [] }; swap(n); S.sheet = ''; S.cm = 'now'; S.view = 'history'; },
  import: () => { // Only council moves. Earlier commits, other branches, agreed points and the room screen keep what they had.
    const old = { proof: { c: REP(20) }, defect: { c: ANS(15) } }, pin = h => { h.pos = { ...h.pos }; for (const k in old) h.pos[k] = { ...old[k], ...h.pos[k] }; };
    all().forEach(c => { if (!c.h.none) pin(c.h); }); const c0 = S.cur === 'compromise' ? S : WORK.compromise; new Set([S, ...Object.entries(WORK).filter(e => e[0] !== S.cur).map(e => e[1])]).forEach(w => { pin(w); pin(w.base); if (w !== c0) return; }); if (S.tv) { S.tv.h = COPY(S.tv.h); pin(S.tv.h); }
    CH.forEach(c => { if (c.x && S === c0 && S.dec[c.id] && !(c.id in S.val)) S.val[c.id] = ver(c.x, S.dec[c.id]); });
    const p = tip('council').id, a = B('proof'), b = B('defect'); a.c = REP(15); a.num.was = { c: 20 }; b.c = ANS(30); b.num.was = { c: 15 }; delete c0.pos.proof; delete c0.pos.defect;
    add({ l: 1, p: [p], m: 'Council mandate, second revision', d: TODAY, who: 'Council', by: 'Iris Blanc', file: 'mandate-council-rev2.docx', h: { side: 'c', dec: { move: 'c' } } }); c0.inc = [{ id: S.cm, pts: ['proof', 'defect'] }]; S.mail = 0; S.sheet = ''; S.view = 'cols'; S.sel = 'proof';
  },
};
let opener;
function act(a) { const [k, ...v] = a.split(':'), open = S.sheet; if (k !== 'menu') S.menu = ''; if (k === 'menu' && v[0] === S.menu) v[0] = ''; if (['sheet', 'origin', 'note'].includes(k) && !open) opener = document.activeElement?.dataset?.a; ACT[k](v.join(':')); draw(); history.replaceState?.(null, '', '#' + hash()); if (['sel', 'step', 'import'].includes(k) || (k === 'view' && S.view !== 'write')) reveal(); if (S.sheet && !open) ($('.sheet input:not([type=checkbox])') || $('.sheet .prime') || $('.sheet button')).focus(); if (open && !S.sheet && opener) $(`[data-a="${CSS.escape(opener)}"]`)?.focus({ preventScroll: true }); if (S.menu) $('.menu button:not(:disabled)')?.focus(); }
addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (b) act(b.dataset.a); else if (S.menu) act('menu:'); });
addEventListener('keydown', e => { if (e.key === 'Escape') { if (S.menu) { const m = S.menu; act('menu:'); $(`[data-a="menu:${m}"]`)?.focus(); } else if (S.sheet) act('sheet:'); }
  if (S.menu && /^Arrow(Up|Down)$/.test(e.key)) { e.preventDefault(); const f = $$('.menu button:not(:disabled)'), i = f.indexOf(document.activeElement); f[(i + (e.key === 'ArrowDown' ? 1 : -1) + f.length) % f.length].focus(); }
  else if (e.altKey && /^Arrow(Up|Down)$/.test(e.key) && !S.sheet) { e.preventDefault(); act('step:' + (e.key === 'ArrowDown' ? 1 : -1)); }
  if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') { e.preventDefault(); if (e.shiftKey) { if (!S.sheet) act('show:'); return; } S.sheet === 'commit' ? $('.sheet .prime:not(:disabled)') && act('commit:') : !S.sheet && act('sheet:commit'); } if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('span[data-a]')) { e.preventDefault(); act(e.target.dataset.a); } if (e.key === 'Tab' && S.sheet) { const f = $$('.sheet button,.sheet input'), i = f.indexOf(document.activeElement); if (e.shiftKey ? i <= 0 : i === f.length - 1) { e.preventDefault(); f.at(e.shiftKey ? -1 : 0).focus(); } } });
addEventListener('input', e => {
  if (e.target.id === 'glass') { S.glass = +e.target.value; document.documentElement.style.setProperty('--g', S.glass + '%'); }
  const follow = () => { $$('[data-state]').forEach(n => n.textContent = state()); $$('.sess').forEach(n => n.outerHTML = session()); };
  if (e.target.dataset.ed) { // typing is kept word for word. Typing over agreed words makes them a proposal again
    const x = B(e.target.dataset.ed), t = e.target.textContent.replace(/\s+/g, ' ').trim(); if (t === (res(x) ?? '')) return;
    if (kind(x)) { S.own[x.id] = t; choose(x.id, 'own'); } else if (t === x.b) delete S.edit[x.id]; else S.edit[x.id] = t; follow();
  }
  if (e.target.dataset.skip) { e.target.checked ? delete S.skip[e.target.dataset.skip] : S.skip[e.target.dataset.skip] = 1; const p = $('.sheet .prime'), n = $$('[data-skip]').filter(c => c.checked).length; p.textContent = L('Commit ', 'Valider ') + n; p.disabled = !n; $('#cnt').innerHTML = counted(); }
  if (e.target.dataset.own) { // redraw only what follows the wording, so the field keeps its caret. The room screen is not touched
    const id = e.target.dataset.own; S.own[id] = e.target.value; choose(id, 'own'); if ($('#draft')) { $('#draft').innerHTML = screen(); $('#show').outerHTML = showBtn(); $('#acts').innerHTML = parkBtn(id); $('.edit .choices').outerHTML = choices(id); } window.typedOwn?.(id); follow(); }
});
addEventListener('beforeinput', e => { if (e.target.dataset?.ed && /insertParagraph|insertLineBreak|format/.test(e.inputType)) e.preventDefault(); });
addEventListener('paste', e => { const t = e.target.closest?.('[data-ed]'); if (t) { e.preventDefault(); document.execCommand('insertText', false, e.clipboardData.getData('text/plain').replace(/\s+/g, ' ')); } });
addEventListener('resize', () => window.after?.());
function start() { const [v, l, k] = location.hash.slice(1).split('-'); if (['write', 'track', 'cols', 'visual', 'room', 'history'].includes(v)) S.view = v; if (l === 'fr' || (!l && navigator.language.startsWith('fr'))) S.lang = 'fr'; S.look = ['light', 'dark'].includes(k) ? k : DIR.look || ''; draw(); if (S.view !== 'write') reveal(); }
