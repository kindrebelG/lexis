// What the map is coloured by. Every lens gives a block a colour and a strength;
// where things lie never changes with it.

// Among how many of `list` a value stands above, from 0 to 1; nothing for zero.
function ranks(ids, value) {
  const sorted = ids.map(i => value[i]).sort((a, b) => a - b), out = new Float64Array(N);
  for (const i of ids) {
    if (!value[i]) continue;
    let lo = 0, hi = sorted.length;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (sorted[mid] < value[i]) lo = mid + 1; else hi = mid; }
    out[i] = Math.max(lo, 1) / sorted.length;
  }
  return out;
}

const files = nodes.map((_, i) => i).filter(i => nodes[i].kind === 'file');
const functions = nodes.map((_, i) => i).filter(i => nodes[i].led !== undefined);
// A file is as hot as the hottest thing in it.
const led = Float64Array.from(nodes, n => n.led || 0), hottest = new Int32Array(N).fill(-1);
const runs = new Uint8Array(N);
for (const i of functions) {
  let f = i;
  while (f > 0 && nodes[f].kind !== 'file') f = parent[f];
  runs[f] = 1;
  if (hottest[f] < 0 || led[i] > led[hottest[f]]) hottest[f] = i;
}
for (const f of files) led[f] = hottest[f] < 0 ? 0 : led[hottest[f]];
const edits = Float64Array.from(nodes, n => (n.past ? n.past[0] : 0));

// How often the tests ran it. Of a file: its busiest function, and how much of
// it no test reaches; files the report does not know stay out of it.
const report = data.report || null;
const ran = Float64Array.from(nodes, n => n.ran || 0), known = new Uint8Array(N), idle = new Float64Array(N), counted = new Float64Array(N);
for (const i of functions) {
  if (nodes[i].ran === undefined) continue;
  let f = i;
  while (f > 0 && nodes[f].kind !== 'file') f = parent[f];
  known[f] = 1;
  ran[f] = Math.max(ran[f], ran[i]);
  counted[f]++;
  if (!nodes[i].ran) idle[f]++;
}
const ranRank = ranks(files.filter(i => known[i]), ran), ranFunctions = ranks(functions.filter(i => nodes[i].ran !== undefined), ran);
const heatRank = ranks(files, led), editRank = ranks(files, edits);
const functionRank = ranks(functions, led);
const shareOf = rank => {
  const of = Float64Array.from(rank);
  for (let i = N - 1; i >= 0; i--) if (nodes[i].kind === 'module') of[i] = kids[i].reduce((s, c) => s + of[c] * size[c], 0) / (size[i] || 1);
  return of;
};
const ranOf = shareOf(ranRank), heatOf = shareOf(heatRank), editsOf = shareOf(editRank);

// Where which kind of test pays: hot is the upper third by calls that lead
// there, moving the upper third by edits.
const HIGH = 2 / 3;
const KINDS = ['bare', 'pin', 'guard', 'outer'];
const advice = nodes.map((n, i) => {
  if (n.kind !== 'file' || !runs[i]) return '';
  const hot = heatRank[i] >= HIGH, moves = editRank[i] >= HIGH;
  if ((hot || moves) && known[i] && idle[i] * 2 > counted[i]) return 'bare';
  return hot ? (moves ? 'guard' : 'pin') : moves ? 'outer' : '';
});
const adviceIn = nodes.map(() => null);
for (let i = N - 1; i >= 0; i--) {
  if (nodes[i].kind === 'file') adviceIn[i] = Object.fromEntries(KINDS.map(k => [k, advice[i] === k ? size[i] : 0]));
  else if (nodes[i].kind === 'module') {
    adviceIn[i] = Object.fromEntries(KINDS.map(k => [k, kids[i].reduce((s, c) => s + (adviceIn[c] ? adviceIn[c][k] : 0), 0)]));
  }
}

// What is written in more than one file. Of a file or folder: how many of its
// lines are, counted once however many copies there are of them.
const fileOf = i => { while (i > 0 && nodes[i].kind !== 'file') i = parent[i]; return i; };
const copies = (data.copies || []).map(([same, at]) => ({ same, at: at.filter(i => valid(i) && nodes[i].kind === 'function') })).filter(c => c.at.length > 1);
const copyOf = new Map(copies.flatMap(c => c.at.map(i => [i, c])));
const doubled = new Float64Array(N), spans = new Map();
for (const i of copyOf.keys()) {
  const f = fileOf(i);
  if (!spans.has(f)) spans.set(f, []);
  spans.get(f).push([nodes[i].line, nodes[i].line + nodes[i].lines]);
}
for (const [f, all] of spans) {
  let to = 0;
  for (const [a, b] of all.sort((p, q) => p[0] - q[0])) { doubled[f] += Math.max(0, b - Math.max(a, to)); to = Math.max(to, b); }
}
for (let i = N - 1; i > 0; i--) if (nodes[i].kind === 'module' || nodes[i].kind === 'file') doubled[parent[i]] += doubled[i];
const written = Float64Array.from(nodes, n => (n.kind === 'file' ? n.lines : 0));
for (let i = N - 1; i > 0; i--) if (nodes[i].kind === 'module' || nodes[i].kind === 'file') written[parent[i]] += written[i];
const shareDoubled = i => Math.min(1, doubled[i] / (written[i] || 1));
// Each copy with each other: [one, other, lines].
const doubles = copies.flatMap(c => c.at.flatMap((a, k) => c.at.slice(k + 1).filter(b => fileOf(a) !== fileOf(b)).map(b => [a, b, Math.min(nodes[a].lines, nodes[b].lines)])));

const isWhole = i => nodes[i].kind === 'module' || nodes[i].kind === 'file';
const LENSES = {
  outside: { name: 'I/O', says: 'Code that uses files, network, databases, programs or the browser itself.', tint: i => (isWhole(i) && outside[i] ? ['outside', .12 + .4 * outside[i]] : null) },
  changes: { name: 'Edits', says: 'How often each file was edited.', there: edits.some(Boolean), tint: i => (isWhole(i) && editsOf[i] ? ['changes', .04 + .8 * editsOf[i] ** 2] : null) },
  heat: { name: 'Callers', says: 'How many functions call it, directly or indirectly.', there: led.some(Boolean), tint: i => {
    const at = isWhole(i) ? heatOf[i] : functionRank[i];
    return at ? ['heat', .04 + .8 * at ** 2] : null;
  } },
  runs: { name: 'Test runs', says: 'How often the tests ran it.', there: !!report && known.some(Boolean), tint: i => {
    const at = isWhole(i) ? ranOf[i] : ranFunctions[i];
    return at ? ['runs', .04 + .8 * at ** 2] : null;
  } },
  copies: { name: 'Duplicates', says: 'Code written in more than one file.', there: copies.length > 0, tint: i => {
    const at = isWhole(i) ? shareDoubled(i) : copyOf.has(i) ? 1 : 0;
    return at ? ['copies', .08 + .47 * at] : null;
  } },
  tests: { name: 'Test advice', says: 'Where tests may pay off. A rule of thumb.', there: led.some(Boolean) && edits.some(Boolean), tint: i => {
    if (!adviceIn[i]) return null;
    const k = KINDS.reduce((a, b) => (adviceIn[i][b] > adviceIn[i][a] ? b : a));
    return adviceIn[i][k] ? [k, .7 * Math.min(1, adviceIn[i][k] / (size[i] || 1))] : null;
  } },
};
const lensThere = k => !!LENSES[k] && LENSES[k].there !== false;
const tint = i => LENSES[state.lens].tint(i);

const ago = seconds => day(seconds * 1000);
const times = n => plural(n, 'edit');
// What the lens knows of one block, in words.
function told(i) {
  const n = nodes[i];
  if (state.lens === 'outside') return n.outside ? 'I/O: ' + n.outside.slice(0, 5).join(', ') : '';
  const heat = !led[i] ? (n.led === 0 || runs[i] ? 'No callers found' : '')
    : `${plural(led[i], 'caller')}, direct or indirect${n.kind === 'file' ? ` (${nodes[hottest[i]].name})` : ''}`;
  const past = n.past ? `${times(n.past[0])} since ${ago(n.past[1])} · last ${ago(n.past[2])}` : '';
  const really = n.ran !== undefined ? (n.ran ? `Ran ${plural(n.ran, 'time')} in tests` : 'No test runs it')
    : known[i] ? `Busiest function ran ${brief(ran[i])}×; ${idle[i]} of ${counted[i]} never run` : report && n.kind === 'file' && runs[i] ? 'Not in report, or changed since' : '';
  if (state.lens === 'copies') {
    const c = copyOf.get(i);
    if (c) return `Also in ${plural(new Set(c.at.filter(j => j !== i).map(fileOf)).size, 'other file')}`;
    return doubled[i] && isWhole(i) ? `${Math.max(1, Math.round(100 * shareDoubled(i)))}% of lines duplicated` : '';
  }
  if (state.lens === 'runs') return really;
  if (state.lens === 'heat') return heat;
  if (state.lens === 'changes') return past;
  if (state.lens === 'tests') return ADVICE[advice[i]]?.[0] || '';
  return '';
}
// Each kind of advice: its name, its sentence, and more.
const ADVICE = {
  bare: ['Untested', 'Tests run under half its functions.', 'Also has many callers or many edits.'],
  pin: ['Unit tests', 'Many callers, few edits.', 'Unit tests pay off here and last.'],
  guard: ['Unit + interface', 'Many callers and many edits.', 'Riskiest code. Test its interface, then its parts.'],
  outer: ['Integration tests', 'Many edits, few callers.', 'Test from outside, so tests survive rewrites.'],
};

const pathOf = i => chain(i).slice(1).map(j => nodes[j].name).join('/');
const brief = n => (n < 1e4 ? n.toLocaleString('en') : n < 1e6 ? Math.round(n / 1e3) + 'k' : (n / 1e6).toFixed(n < 1e7 ? 1 : 0) + 'M');
// The places worth naming under each lens: a heading, and rows of place and words.
function telling() {
  const top = (ids, by, n = 6) => ids.slice().sort((a, b) => by(b) - by(a) || size[b] - size[a] || a - b).slice(0, n);
  if (state.lens === 'changes') {
    const still = files.filter(i => nodes[i].past && !edits[i] && size[i] >= 30);
    return [['Most edited', top(files.filter(i => edits[i]), i => edits[i]).map(i => [i, times(edits[i])])],
      ['Longest unedited', top(still, i => -nodes[i].past[1]).map(i => [i, 'since ' + ago(nodes[i].past[1])])]];
  }
  if (state.lens === 'heat') return [['Most callers', top(functions.filter(i => led[i]), i => led[i], 10).map(i => [i, plural(led[i], 'caller')])]];
  if (state.lens === 'copies') {
    const pairs = new Map();
    for (const [a, b, n] of doubles) {
      const meet = common(a, b), under = i => { while (parent[i] !== meet) i = parent[i]; return i; };
      const [p, q] = [under(a), under(b)].sort((x, y) => x - y), key = p * N + q;
      if (!pairs.has(key)) pairs.set(key, [p, q, 0]);
      pairs.get(key)[2] += n;
    }
    const shared = [...pairs.values()].sort((p, q) => q[2] - p[2]).slice(0, 6);
    return [['Share most', shared.map(([p, q, n]) => [p, `⇄ ${nodes[q].name} · ${plural(n, 'line')}`])],
      ['Most copies', copies.map(c => [c, nodes[c.at[0]].lines * (c.at.length - 1)]).sort((p, q) => q[1] - p[1]).slice(0, 8)
        .map(([c]) => [c.at[0], `×${c.at.length} · ${plural(nodes[c.at[0]].lines, 'line')}`])]];
  }
  if (state.lens === 'runs') {
    const asked = functions.filter(i => nodes[i].ran !== undefined);
    return [['Run most', top(asked.filter(i => ran[i]), i => ran[i], 8).map(i => [i, '×' + brief(ran[i])])],
      ['Never run, many callers', top(asked.filter(i => !ran[i] && led[i]), i => led[i], 8).map(i => [i, plural(led[i], 'caller')])]];
  }
  if (state.lens === 'tests') {
    return ['bare', 'guard', 'pin', 'outer'].map(k => [ADVICE[k][0], top(files.filter(i => advice[i] === k), i => (k === 'pin' || k === 'bare' ? heatRank[i] : k === 'outer' ? editRank[i] : heatRank[i] * editRank[i]), 5)
      .map(i => [i, `${plural(led[i], 'caller')} · ${plural(edits[i], 'edit')}`])]);
  }
  return [];
}
