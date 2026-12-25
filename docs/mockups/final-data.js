// Two synthetic projects for the final mockup. Interface labels are [English, French]. Document text is never translated.
// Block: b is the starting text (null: absent). v holds each source's text where it differs (null: deleted).
// was: what the source asked for before. multi: additions that can be kept together. All names are fictional.
const PUB = n => `Each Party shall publish its measurements within ${n} working days.`;
const DUE = n => `Contributions are due within ${n} days of the call for funds.`;
const ANS = n => `A Party has ${n} days to answer a complaint.`;
const day = (n, m) => [`${n} ${m}`, `${n} ${{ Jan: 'janv.', Feb: 'févr.', Mar: 'mars' }[m]}`];
const TODAY = day(17, 'Mar');

/* ---------- 1. a negotiation between two parties ---------- */
const OLD = { c: { proof: PUB(30), pay: DUE(40) }, a: { price: '75,000', pay: DUE(80) } }; // positions before session 2
const WHY = { price: 'Council accepts 62,000 if the flood reserve stays open.', contact: 'Each Party pays for its own deputy.', silence: 'Reporting period in Article 3' };
const DEPUTY = 'Each Party shall name one contact point and one deputy within 30 days of entry into force.', FIVE = 'Unresolved disputes are referred to a joint committee of five members.';
const S1 = { contact: { k: 'c', txt: DEPUTY, ok: 1, why: WHY.contact }, repair: { k: 'c', txt: FIVE, ok: 1, why: '' } };
const S2 = { ...S1, price: { k: 'a', txt: '62,000', ok: 1, why: WHY.price } };
const SPLIT = 'Contributions are due in two equal parts, within 30 and 90 days of the call for funds.';

const MAREL = {
  key: 'marel', kind: 'neg', name: ['River Marel agreement', 'Accord sur la Marel'], what: ['Negotiation', 'Négociation'],
  title: 'Draft Agreement on Shared Monitoring of the River Marel',
  base: { name: ['Proposal', 'Proposition'], branch: 'main' }, result: { name: ['Compromise', 'Compromis'], branch: 'compromise' }, next: 'Session 3',
  srcs: [{ id: 'c', name: ['Council', 'Conseil'], branch: 'council' }, { id: 'a', name: ['Assembly', 'Assemblée'], branch: 'assembly' }],
  secs: [{ id: 'purpose', t: 'Purpose' }, { id: 'contacts', t: 'Contact points' }, { id: 'proofs', t: 'Reporting' }, { id: 'prices', t: 'Contributions', head: ['Parties', 'Yearly amount (€)'] }, { id: 'payment', t: 'Due dates' }, { id: 'delivery', t: 'Access to data' }, { id: 'acceptance', t: 'Settlement of disputes' }, { id: 'cancel', t: 'Withdrawal' }],
  blocks: [
    { id: 'scope', sec: 'purpose', b: 'This Agreement establishes common monitoring of water quality on the River Marel and its tributaries.', v: { a: 'This Agreement establishes common monitoring of water quality on the River Marel and its tributaries and connected groundwater.' }, what: ['Groundwater added to the scope', 'Eaux souterraines ajoutées au champ'] },
    { id: 'work', sec: 'purpose', b: 'Monitoring covers flow, temperature, nutrients and industrial pollutants.' },
    { id: 'contact', sec: 'contacts', b: 'Each Party shall name one contact point within 30 days of entry into force.', v: { c: DEPUTY }, what: ['A deputy contact point', 'Un point de contact suppléant'] },
    { id: 'proof', sec: 'proofs', b: PUB(10), v: { c: PUB(20), a: PUB(5) }, was: { c: '30' }, unit: [' working days', ' jours ouvrés'], what: ['Time to publish measurements', 'Délai de publication des mesures'], note: ['Council came down from 30 to 20 since session 2.', 'Le Conseil est passé de 30 à 20 depuis la session 2.'] },
    { id: 'silence', sec: 'proofs', b: 'Data not contested within that period are deemed accepted.', v: { c: null }, what: ['Silence counts as acceptance', 'Le silence vaut acceptation'], note: ['Do not reopen before Article 3 is settled.', 'Ne pas rouvrir avant l’article 3.'] },
    { id: 'r1', sec: 'prices', row: 'Upstream Parties', b: '380,000' }, { id: 'r2', sec: 'prices', row: 'Downstream Parties', b: '1,145,000' },
    { id: 'price', sec: 'prices', row: 'Observers', b: '42,000', v: { a: '62,000' }, was: { a: '75,000' }, what: ['Contribution of observers', 'Contribution des observateurs'] },
    { id: 'maint', sec: 'prices', row: 'Flood reserve', b: null, v: { c: '65,000' }, what: ['A flood reserve', 'Une réserve pour les crues'] },
    { id: 'move', sec: 'payment', move: 'delivery', b: 'stay', v: { c: 'go' }, lab: { stay: ['After Contributions', 'Après « Contributions »'], go: ['After Access to data', 'Après « Access to data »'] }, what: ['Place of the due dates article', 'Place de l’article « Due dates »'] },
    { id: 'pay', sec: 'payment', b: DUE(30), v: { c: DUE(45), a: DUE(60) }, was: { c: '40', a: '80' }, unit: [' days', ' jours'], what: ['Time to pay contributions', 'Délai de versement des contributions'], note: ['Assembly can live with 45 if we say calendar days. Ask Council first.', 'L’Assemblée peut accepter 45 si l’on écrit « calendar days ». Demander d’abord au Conseil.'] },
    { id: 'stage', sec: 'payment', b: 'Late payment suspends the right to vote.' },
    { id: 'weeks', sec: 'delivery', b: 'Measurements are open to the public free of charge.' }, { id: 'monday', sec: 'delivery', b: 'Raw data are kept for ten years.' },
    { id: 'consent', sec: 'delivery', b: null, v: { c: 'Access may be delayed where public safety requires it.' }, what: ['Delayed access for public safety', 'Accès différé pour sécurité publique'] },
    { id: 'defect', sec: 'acceptance', b: ANS(15), v: { a: ANS(30) }, unit: [' days', ' jours'], what: ['Time to answer a complaint', 'Délai de réponse à une plainte'] },
    { id: 'repair', sec: 'acceptance', b: 'Unresolved disputes are referred to a joint committee.', v: { c: FIVE, a: FIVE }, what: ['A committee of five members', 'Un comité de cinq membres'] },
    { id: 'notice', sec: 'cancel', b: 'Any Party may withdraw with 12 months’ written notice.' },
  ],
  sel: 'pay', own: { pay: 'Contributions are due within 45 calendar days of the call for funds.' },
  now: { dec: S2, park: { silence: WHY.silence }, edit: {}, pos: {} },
  others: { 'chair-idea': { dec: { ...S1, pay: { k: 'own', txt: SPLIT, why: '' } }, park: {}, edit: {}, pos: OLD } },
  commits: [
    { id: '4e1a9c2', br: 'main', p: [], m: 'Proposal by the secretariat', d: day(3, 'Feb'), who: 'Secretariat', tag: 'proposal', none: 1 },
    { id: 'a90c3be', br: 'council', src: 'c', p: ['4e1a9c2'], m: 'Council mandate', d: day(20, 'Feb'), who: 'Council', by: 'Iris Blanc', file: 'mandate-council.docx', c: { pos: OLD } },
    { id: 'e3f6128', br: 'assembly', src: 'a', p: ['4e1a9c2'], m: 'Assembly amendments', d: day(24, 'Feb'), who: 'Assembly', by: 'Iris Blanc', file: 'amendments-assembly.odt', c: { pos: OLD } },
    { id: 'c52d810', br: 'compromise', p: ['4e1a9c2', 'a90c3be', 'e3f6128'], m: 'Open the negotiation', d: day(2, 'Mar'), who: 'Iris Blanc', c: { pos: OLD, dec: {} } },
    { id: '9b03f7d', br: 'compromise', p: ['c52d810'], m: 'Session 1', d: day(3, 'Mar'), who: 'Iris Blanc', tag: 'session-1', c: { pos: OLD, dec: S1 } },
    { id: '1f7ab36', br: 'chair-idea', p: ['9b03f7d'], m: 'What if payments were split', d: day(5, 'Mar'), who: 'Iris Blanc', c: { pos: OLD, dec: { ...S1, pay: { k: 'own', txt: SPLIT, why: '' } } } },
    { id: '77e0d4a', br: 'council', src: 'c', p: ['a90c3be'], m: 'Council mandate, revised', d: day(9, 'Mar'), who: 'Council', by: 'Iris Blanc', file: 'mandate-council-rev1.docx', c: { pos: {} } },
    { id: '58c2b0d', br: 'assembly', src: 'a', p: ['e3f6128'], m: 'Assembly, stated in session 2', d: day(10, 'Mar'), who: 'Assembly', by: 'Iris Blanc', c: { pos: {} } },
    { id: 'd4418fe', br: 'compromise', p: ['9b03f7d', '77e0d4a', '58c2b0d'], m: 'Session 2', d: day(10, 'Mar'), who: 'Iris Blanc', tag: 'session-2', c: { pos: {}, dec: S2, park: { silence: WHY.silence } } },
  ],
  inbox: [
    { name: 'mandate-council-rev2.docx', kind: 'back', src: 'c', m: 'Council mandate, second revision', pos: { proof: PUB(15), defect: ANS(30) },
      bases: [{ id: 'd4418fe', why: ['Without its tracked changes, this file is word for word what you exported on 10 March.', 'Sans ses modifications suivies, ce fichier est mot pour mot celui que vous avez exporté le 10 mars.'] }], base: 'd4418fe',
      silent: ['defect'], keep: [['12 comments kept with their passages', '12 commentaires gardés avec leurs passages']], lose: [] },
    { name: 'assembly_v4 (final).odt', kind: 'back', src: 'a', m: 'Assembly amendments, March', pos: { pay: DUE(50) },
      bases: [{ id: 'd4418fe', why: ['Closest text: 1 passage differs.', 'Texte le plus proche : 1 passage diffère.'] }, { id: '9b03f7d', why: ['Also possible: 3 passages differ.', 'Possible aussi : 3 passages diffèrent.'] }], base: '',
      silent: [], keep: [], lose: [['One text box on page 2 is kept in the original file. Its text is not in the document.', 'Une zone de texte, page 2, reste dans le fichier d’origine. Son texte n’est pas dans le document.']] },
  ],
};

/* ---------- 2. a plan assembled from five contributions ---------- */
const HOMES = 'Each year, 3,500 homes are renovated, social housing first.', YARDS = 'Trees are planted in every town centre and school yard.', YEARLY = 'Progress is reported to the regional assembly every year.';
const BUSES = 'Twelve bus lines switch to electric vehicles by 2029, starting with the three busiest.', TICKET = 'One ticket covers buses, trains and shared bicycles from 2028.';
const PLAN_OLD = { h: { homes: 'Each year, 5,000 homes are renovated, social housing first.' } };
const G1 = { buses: { k: 't', txt: BUSES, ok: 1, why: '' }, trees: { k: 'h', txt: YARDS, ok: 1, why: '' } };
const G2 = { ...G1, ticket: { k: 't', txt: TICKET, ok: 1, why: 'Finance has checked the cost for the first year.' }, follow: { k: 'f', txt: YEARLY, ok: 1, why: '' } };

const PLAN = {
  key: 'plan', kind: 'agg', name: ['Regional climate plan', 'Plan climat régional'], what: ['Assembled document', 'Document assemblé'],
  title: 'Regional Climate Plan 2027–2030',
  base: { name: ['Outline', 'Canevas'], branch: 'main' }, result: { name: ['Joint text', 'Texte commun'], branch: 'joint-text' }, next: 'Drafting group 3',
  srcs: [{ id: 't', name: ['Transport', 'Transports'], branch: 'transport' }, { id: 'h', name: ['Housing', 'Logement'], branch: 'housing' }, { id: 'e', name: ['Energy', 'Énergie'], branch: 'energy' }, { id: 'f', name: ['Finance', 'Finances'], branch: 'finance' }, { id: 'n', name: ['Nature', 'Nature'], branch: 'nature' }],
  secs: [{ id: 'aim', t: 'Aim' }, { id: 'state', t: 'Where we stand' }, { id: 'transport', t: 'Getting around' }, { id: 'homes', t: 'Buildings' }, { id: 'energy', t: 'Energy' }, { id: 'nature', t: 'Nature and water' }, { id: 'budget', t: 'Budget', head: ['Chapter', '2027–2030 (€ million)'] }, { id: 'follow', t: 'Follow-up' }],
  blocks: [
    { id: 'aim1', sec: 'aim', b: 'The region will cut its emissions by 40% by 2030, compared with 2015.', v: { e: 'The region will cut its emissions by 45% by 2030, compared with 2015.', f: 'The region will cut its emissions by 40% by 2030, compared with 2015, within the adopted budget.' }, what: ['The 2030 target', 'L’objectif 2030'], note: ['The steering group decides this one. Bring both figures on Friday.', 'Le comité de pilotage tranchera. Apporter les deux chiffres vendredi.'] },
    { id: 'state1', sec: 'state', b: 'Transport and heating produce two thirds of regional emissions.', v: { t: 'Transport produces 38% of regional emissions and heating 29%.' }, what: ['Share of transport and heating', 'Part des transports et du chauffage'] },
    { id: 'state2', sec: 'state', b: 'Emissions have fallen by 9% since 2015.' },
    { id: 'buses', sec: 'transport', b: 'Transport department to complete: measures and dates.', v: { t: BUSES }, what: ['Electric buses', 'Bus électriques'] },
    { id: 'ticket', sec: 'transport', b: null, v: { t: TICKET }, what: ['One ticket for all transport', 'Un billet unique'] },
    { id: 'homes', sec: 'homes', b: 'Each year, 2,000 homes are renovated.', v: { h: HOMES, e: 'Each year, 3,000 homes are renovated.', f: 'Each year, 2,000 homes are renovated, subject to state funding.' }, was: { h: '5,000' }, what: ['Homes renovated each year', 'Logements rénovés chaque année'], note: ['Housing and Finance meet on the 19th.', 'Logement et Finances se voient le 19.'] },
    { id: 'heat', sec: 'homes', b: 'Public buildings are heated to 19 °C at most.', v: { h: 'Public buildings are heated to 19 °C at most, except schools and care homes.' }, what: ['Exceptions to the 19 °C limit', 'Exceptions à la limite de 19 °C'] },
    { id: 'mv', sec: 'energy', move: 'transport', b: 'stay', v: { e: 'go' }, lab: { stay: ['After Buildings', 'Après « Buildings »'], go: ['After Getting around', 'Après « Getting around »'] }, what: ['Place of the energy chapter', 'Place du chapitre « Energy »'] },
    { id: 'network', sec: 'energy', b: 'The heat network is extended by 40 km.', v: { e: 'The heat network is extended by 60 km.' }, unit: [' km', ' km'], what: ['Length of the heat network', 'Longueur du réseau de chaleur'] },
    { id: 'solar', sec: 'energy', multi: 1, b: null, v: { e: 'Solar panels are installed on every public roof strong enough to carry them.', t: 'Bus depots produce part of the power used by electric buses.', n: 'No new solar site is built on farmland or in protected areas.' }, what: ['Solar power, three contributions', 'Solaire, trois contributions'], note: ['These complete each other. Keep Nature’s sentence last.', 'Ces phrases se complètent. Garder celle de Nature en dernier.'] },
    { id: 'wet', sec: 'nature', b: '300 hectares of wetlands are restored.', v: { n: '500 hectares of wetlands are restored, upstream of towns first.' }, what: ['Wetlands to restore', 'Zones humides à restaurer'] },
    { id: 'trees', sec: 'nature', b: 'Trees are planted in every town centre.', v: { h: YARDS, n: YARDS }, what: ['Trees in school yards', 'Arbres dans les cours d’école'] },
    { id: 'rivers', sec: 'nature', b: null, v: {}, what: ['More room for rivers', 'Plus de place pour les rivières'] },
    { id: 'm1', sec: 'budget', row: 'Getting around', b: '120.0', v: { t: '138.0' }, what: ['Budget for transport', 'Budget des transports'] },
    { id: 'm2', sec: 'budget', row: 'Buildings', b: '85.0', v: { h: '112.0', f: '90.0' }, what: ['Budget for buildings', 'Budget des bâtiments'] },
    { id: 'm3', sec: 'budget', row: 'Energy', b: '64.0' }, { id: 'm4', sec: 'budget', row: 'Nature and water', b: '18.0', v: { n: '26.0' }, what: ['Budget for nature and water', 'Budget nature et eau'] },
    { id: 'follow', sec: 'follow', b: 'Progress is reported to the regional assembly every two years.', v: { f: YEARLY, n: YEARLY }, what: ['How often progress is reported', 'Fréquence du bilan'] },
    { id: 'online', sec: 'follow', b: 'Indicators are published online.' },
  ],
  sel: 'homes', own: { homes: 'Each year, 3,000 homes are renovated, social housing first.' },
  now: { dec: G2, park: { aim1: 'Decision of the steering group' }, edit: {}, pos: {} },
  others: { 'short-version': { dec: { ...G1, solar: { k: ['e'], txt: ['Solar panels are installed on every public roof strong enough to carry them.'], why: '' } }, park: {}, edit: { online: 'Indicators are online.' }, pos: PLAN_OLD } },
  commits: [
    { id: 'b7d20e1', br: 'main', p: [], m: 'Outline by the steering group', d: day(12, 'Jan'), who: 'Steering group', tag: 'outline', none: 1 },
    { id: '20fa4c8', br: 'transport', src: 't', p: ['b7d20e1'], m: 'Transport contribution', d: day(2, 'Feb'), who: 'Transport', by: 'Iris Blanc', file: 'transport.docx', c: { pos: PLAN_OLD } },
    { id: '6c1e97b', br: 'housing', src: 'h', p: ['b7d20e1'], m: 'Housing contribution', d: day(4, 'Feb'), who: 'Housing', by: 'Iris Blanc', file: 'housing-chapter.docx', c: { pos: PLAN_OLD } },
    { id: 'f03b5d2', br: 'energy', src: 'e', p: ['b7d20e1'], m: 'Energy contribution', d: day(5, 'Feb'), who: 'Energy', by: 'Iris Blanc', file: 'energy.md', c: { pos: PLAN_OLD } },
    { id: '91aa7e4', br: 'finance', src: 'f', p: ['b7d20e1'], m: 'Finance review', d: day(9, 'Feb'), who: 'Finance', by: 'Iris Blanc', file: 'plan-finance-review.docx', c: { pos: PLAN_OLD } },
    { id: 'd8c6013', br: 'nature', src: 'n', p: ['b7d20e1'], m: 'Nature contribution', d: day(11, 'Feb'), who: 'Nature', by: 'Iris Blanc', file: 'nature.odt', c: { pos: PLAN_OLD } },
    { id: '3ab94f0', br: 'joint-text', p: ['b7d20e1', '20fa4c8', '6c1e97b', 'f03b5d2', '91aa7e4', 'd8c6013'], m: 'Bring the contributions together', d: day(16, 'Feb'), who: 'Iris Blanc', c: { pos: PLAN_OLD, dec: {} } },
    { id: 'e52d7a9', br: 'joint-text', p: ['3ab94f0'], m: 'Drafting group 1', d: day(24, 'Feb'), who: 'Iris Blanc', tag: 'group-1', c: { pos: PLAN_OLD, dec: G1 } },
    { id: '0d7f1c6', br: 'short-version', p: ['e52d7a9'], m: 'Two-page version for the press', d: day(2, 'Mar'), who: 'Iris Blanc', c: { pos: PLAN_OLD, dec: { ...G1, solar: { k: ['e'], txt: ['Solar panels are installed on every public roof strong enough to carry them.'], why: '' } }, edit: { online: 'Indicators are online.' } } },
    { id: '48be3d5', br: 'housing', src: 'h', p: ['6c1e97b'], m: 'Housing, new figures', d: day(6, 'Mar'), who: 'Housing', by: 'Iris Blanc', file: 'housing-chapter-2.docx', c: { pos: {} } },
    { id: 'c9107fa', br: 'joint-text', p: ['e52d7a9', '48be3d5'], m: 'Drafting group 2', d: day(10, 'Mar'), who: 'Iris Blanc', tag: 'group-2', c: { pos: {}, dec: G2, park: { aim1: 'Decision of the steering group' } } },
  ],
  inbox: [
    { name: 'note-rivers-nature.docx', kind: 'new', src: 'n', m: 'Nature, note on rivers', pos: { rivers: 'Rivers are given more room in the four areas that flood most often.' }, base: 'c9107fa', bases: [],
      place: [
        { t: 'Rivers are given more room in the four areas that flood most often.', to: 'nature', why: ['New text. The heading “Rivers” is close to “Nature and water”.', 'Texte nouveau. Le titre « Rivers » est proche de « Nature and water ».'] },
        { t: YARDS, same: 1, to: 'nature', why: ['Already in the joint text, word for word. Not added twice.', 'Déjà dans le texte commun, mot pour mot. Pas ajouté deux fois.'] },
        { t: 'Contact: water office, second floor.', to: '', why: ['No matching chapter.', 'Aucun chapitre correspondant.'] },
      ], silent: [], keep: [], lose: [] },
    { name: 'plan_2023_v1.docx, v2, v3-FINAL', kind: 'many', src: '', m: '', branch: 'plan-2023', bases: [], base: 'ok', pos: {},
      files: [{ n: 'plan_2023_v1.docx', d: ['9 May 2022', '9 mai 2022'], c: ['First version', 'Première version'] }, { n: 'plan_2023_v2.docx', d: ['30 Sep 2022', '30 sept. 2022'], c: ['41 changes', '41 changements'] }, { n: 'plan_2023_v3-FINAL.docx', d: ['12 Jan 2023', '12 janv. 2023'], c: ['17 changes', '17 changements'] }], silent: [], keep: [], lose: [] },
  ],
};
const PROJECTS = { marel: MAREL, plan: PLAN };
