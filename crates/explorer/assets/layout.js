// Boxes in boxes. In every box, at every depth, what nothing else in it uses
// lies along the edge, and what the others are built on lies in the middle.
// Each node's box is kept as fractions of its parent's inner box, and headers
// and gaps are added in screen pixels, so names keep the same size at every zoom.
const fx = new Float64Array(N), fy = new Float64Array(N), fw = new Float64Array(N), fh = new Float64Array(N);
const HEAD = 21, PAD = 4, GAP = 2;

// The children of every box from the edge to the middle.
const inwards = (() => {
  const between = new Map();
  for (const [a, b, n] of links) {
    const meet = common(a, b);
    if (a === b || meet === a || meet === b) continue;
    let from = a, to = b;
    while (parent[from] !== meet) from = parent[from];
    while (parent[to] !== meet) to = parent[to];
    if (!between.has(meet)) between.set(meet, new Map());
    const uses = between.get(meet), key = from * N + to;
    uses.set(key, (uses.get(key) || 0) + n);
  }
  return kids.map((ids, box) => {
    const uses = [...(between.get(box) || [])].map(([key, n]) => ({ from: Math.floor(key / N), to: key % N, n }));
    // The strongest uses give the direction; one that would close a circle does not.
    uses.sort((a, b) => b.n - a.n || a.from - b.from || a.to - b.to);
    const next = new Map(ids.map(i => [i, []]));
    const leads = (from, to) => {
      const met = new Set([from]), todo = [from];
      while (todo.length) {
        const at = todo.pop();
        if (at === to) return true;
        for (const n of next.get(at)) if (!met.has(n)) { met.add(n); todo.push(n); }
      }
      return false;
    };
    const used = new Map(ids.map(i => [i, 0]));
    for (const u of uses.slice(0, 3000)) {
      if (leads(u.to, u.from)) continue;
      next.get(u.from).push(u.to);
      used.set(u.to, used.get(u.to) + 1);
    }
    const step = new Map(ids.map(i => [i, 0]));
    const ready = ids.filter(i => !used.get(i));
    while (ready.length) {
      const at = ready.pop();
      for (const n of next.get(at)) {
        step.set(n, Math.max(step.get(n), step.get(at) + 1));
        used.set(n, used.get(n) - 1);
        if (!used.get(n)) ready.push(n);
      }
    }
    return ids.slice().sort((a, b) => step.get(a) - step.get(b) || outside[b] - outside[a] || size[b] - size[a] || a - b);
  });
})();

// Lays `order` around the edge of a width x height box, row by row, each row
// along the next side, so the last come to lie in the middle.
function wind(order, width, height) {
  const scale = width * height / order.reduce((s, i) => s + size[i], 0);
  let x = 0, y = 0, w = width, h = height, start = 0, side = w >= h ? 3 : 0;
  while (start < order.length) {
    const flat = side % 2 === 0, long = flat ? w : h;
    let end = start, sum = 0, worst = Infinity;
    while (end < order.length) {
      const next = sum + size[order[end]] * scale, thick = next / long;
      let ratio = 0;
      for (let k = start; k <= end; k++) {
        const len = size[order[k]] * scale / thick;
        ratio = Math.max(ratio, len / thick, thick / len);
      }
      if (ratio > worst) break;
      worst = ratio; sum = next; end++;
    }
    const thick = sum / long;
    for (let k = start, off = 0; k < end; k++) {
      const i = order[k], len = size[i] * scale / thick;
      fx[i] = (flat ? x + off : side === 1 ? x + w - thick : x) / width;
      fy[i] = (flat ? (side === 0 ? y : y + h - thick) : y + off) / height;
      fw[i] = (flat ? len : thick) / width;
      fh[i] = (flat ? thick : len) / height;
      off += len;
    }
    if (flat) { h -= thick; if (side === 0) y += thick; } else { w -= thick; if (side === 3) x += thick; }
    start = end;
    side = (side + 1) % 4;
  }
}

// `shape` is the width / height of the view. Boxes lean towards it, so going in
// fills the screen.
function layout(width, height) {
  if (state.as === 'honeycomb') return layoutComb();
  const shape = Math.max(.6, Math.min(1.7, width / height));
  const w = new Float64Array(N), h = new Float64Array(N);
  w[0] = width; h[0] = height;
  for (let i = 0; i < N; i++) {
    if (!kids[i].length) continue;
    const iw = Math.max(w[i], 1e-6), ih = Math.max(h[i] * .95, 1e-6);
    // Squeezing x by a little before laying them out makes the boxes wider than tall.
    const lean = Math.sqrt(shape);
    wind(inwards[i], iw / lean, ih);
    for (const c of kids[i]) { w[c] = fw[c] * iw; h[c] = fh[c] * ih; }
  }
}

// Screen boxes for every node, given the box of the repository.
const X = new Float64Array(N), Y = new Float64Array(N), W = new Float64Array(N), H = new Float64Array(N);
function project(root) {
  if (state.as === 'honeycomb') return projectComb(root);
  X[0] = root.x; Y[0] = root.y; W[0] = root.w; H[0] = root.h;
  for (let i = 1; i < N; i++) { const p = parent[i]; place(i, X[p], Y[p], W[p], H[p]); }
}

// Puts node i on screen inside the box of its parent.
function place(i, x, y, w, h) {
  const pad = Math.min(PAD, w * .03, h * .03), head = parent[i] ? Math.min(HEAD, h * .22) : pad;
  const iw = w - 2 * pad, ih = h - head - pad;
  const gap = Math.min(GAP, fw[i] * iw * .1, fh[i] * ih * .1);
  X[i] = x + pad + fx[i] * iw + gap;
  Y[i] = y + head + fy[i] * ih + gap;
  W[i] = fw[i] * iw - 2 * gap;
  H[i] = fh[i] * ih - 2 * gap;
}

// The box the repository must have for node i to fill `view`: `project` undone.
function frame(i, view) {
  if (state.as === 'honeycomb') return frameComb(i, view);
  let { x, y, w, h } = view;
  for (; i > 0; i = parent[i]) {
    const gx = Math.min(GAP, w * .125), gy = Math.min(GAP, h * .125);
    const iw = (w + 2 * gx) / fw[i], ih = (h + 2 * gy) / fh[i];
    const p = parent[i], head = p ? HEAD : PAD;
    x = x - gx - fx[i] * iw - PAD;
    y = y - gy - fy[i] * ih - head;
    w = iw + 2 * PAD;
    h = ih + head + PAD;
  }
  return { x, y, w, h };
}
