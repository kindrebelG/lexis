// The data, read once and indexed. Parents come before their children, so most
// questions are answered by one pass over the ids.
const data = JSON.parse(document.getElementById('data').textContent);
const nodes = data.nodes || [];
if (!nodes.length) nodes.push({ parent: -1, kind: 'module', name: data.name || 'repository', lines: 0 });
const N = nodes.length;
const parent = Int32Array.from(nodes, (n, i) => (i ? n.parent : -1));
const kids = Array.from({ length: N }, () => []);
for (let i = 1; i < N; i++) kids[parent[i]].push(i);

const depth = new Int32Array(N);
for (let i = 1; i < N; i++) depth[i] = depth[parent[i]] + 1;

// Room on the map follows lines of code; a small floor keeps one-liners visible.
const size = Float64Array.from(nodes, n => (n.lines || 0));
for (let i = N - 1; i >= 0; i--) {
  if (!kids[i].length) size[i] = Math.max(size[i], 4);
  else size[i] = kids[i].reduce((sum, c) => sum + size[c], 0);
}

// Subtree of i is every j with first[i] <= first[j] <= last[i].
const first = new Int32Array(N), last = new Int32Array(N);
for (let i = 0, at = 0, stack = [0]; stack.length; at++) {
  i = stack.pop();
  first[i] = at;
  for (let k = kids[i].length - 1; k >= 0; k--) stack.push(kids[i][k]);
}
for (let i = N - 1; i >= 0; i--) {
  const k = kids[i];
  last[i] = k.length ? last[k[k.length - 1]] : first[i];
}
const within = (inner, outer) => first[inner] >= first[outer] && first[inner] <= last[outer];
const common = (a, b) => { while (!within(b, a)) a = parent[a]; return a; };
const chain = i => { const out = []; for (; i >= 0; i = parent[i]) out.push(i); return out.reverse(); };

// Addresses by name, so a saved link survives a later run that renumbers nodes.
const seen = new Map();
const segment = nodes.map((n, i) => {
  const key = parent[i] + '/' + n.name;
  const nth = seen.get(key) || 0;
  seen.set(key, nth + 1);
  return encodeURIComponent(n.name) + (nth ? '*' + nth : '');
});
const byPath = new Map();
const paths = [];
for (let i = 0; i < N; i++) {
  paths[i] = i === 0 ? '' : (parent[i] ? paths[parent[i]] + '/' : '') + segment[i];
  byPath.set(paths[i], i);
}
const where = i => chain(i).slice(1, -1).map(j => nodes[j].name).join(' › ');

const valid = i => Number.isInteger(i) && i >= 0 && i < N;
const links = (data.links || []).filter(l => valid(l[0]) && valid(l[1]));
const concepts = (data.concepts || []).map(c => {
  const places = (c.places || []).filter(p => valid(p[0]));
  return { ...c, places, total: places.reduce((s, p) => s + p[1], 0) };
});
const notes = (data.notes || []).map(n => ({ ...n, at: (n.at || []).filter(valid) }))
  .sort((a, b) => b.weight - a.weight);
// Which way the parts lean, as found by the analysis.
const lean = data.rings || { parts: [], uses: [], circles: [], lines: 0, free: 0 };
const partOf = new Int32Array(N).fill(-1);
lean.parts.forEach((p, k) => { if (valid(p.at)) partOf[p.at] = k; });
for (let i = 1; i < N; i++) if (partOf[i] < 0) partOf[i] = partOf[parent[i]];
const back = lean.uses.filter(u => u[3] && u[7]).sort((a, b) => b[2] - a[2]);
const backPairs = new Set(back.map(u => u[0] + '>' + u[1]));
const goesBack = l => backPairs.has(partOf[l[0]] + '>' + partOf[l[1]]);
// The share of a block's code in files that deal with the outside themselves.
const outside = Float64Array.from(nodes, n => (n.outside ? 1 : 0));
for (let i = N - 1; i >= 0; i--) {
  if (nodes[i].kind === 'module') outside[i] = kids[i].reduce((s, c) => s + outside[c] * size[c], 0) / (size[i] || 1);
}

const past = data.history || [];

// "Modules" counts the parts directly under the repository.
const topOf = i => { while (depth[i] > 1) i = parent[i]; return i; };

// Lines of code: of a folder, those of the files in it.
const loc = Float64Array.from(nodes, n => (n.kind === 'module' ? 0 : n.lines || 0));
for (let i = N - 1; i > 0; i--) if (nodes[parent[i]].kind === 'module') loc[parent[i]] += loc[i];
const KIND_NAMES = { module: 'folder', contract: 'interface', choice: 'enum' };
const kindName = i => KIND_NAMES[nodes[i].kind] || nodes[i].kind;

// Files and parts in a circle, as the analysis found them.
const circleOf = new Map((lean.circles || []).flatMap((c, k) => c.map(i => [i, k])));
const circling = new Set([...circleOf.keys(), ...lean.parts.filter(p => valid(p.at) && p.at > 0 && Number.isInteger(p.circle)).map(p => p.at)]);

const plural = (n, one, many) => n.toLocaleString('en') + ' ' + (n === 1 ? one : many || one + 's');
