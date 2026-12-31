// The same repository as a honeycomb. Every file is one or more cells and every
// folder one patch of them. What the rest is built on is laid down first, and
// everything else grows around it, so what only uses others ends up at the rim.
// Positions are kept in cell radii. Definitions stay boxes, inside their file.
const isFolder = i => nodes[i].kind === 'module';
const isPlot = i => !isFolder(i) && (i === 0 || isFolder(parent[i]));
const plotOf = i => { while (i > 0 && !isPlot(i)) i = parent[i]; return i; };
const SIDES = [[1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]];
// The two corners between which the side towards SIDES[d] runs.
const ENDS = [[0, 1], [5, 0], [4, 5], [3, 4], [2, 3], [1, 2]];
const CORNERS = [-30, 30, 90, 150, 210, 270].map(a => [Math.cos(a * Math.PI / 180), Math.sin(a * Math.PI / 180)]);
const HALF = Math.sqrt(3) / 2, OFF = 5000, SPAN = 10000;
const cellAt = (q, r) => (q + OFF) * SPAN + r + OFF;
const cellQ = k => Math.floor(k / SPAN) - OFF, cellR = k => k % SPAN - OFF;
const cellX = k => 2 * HALF * (cellQ(k) + cellR(k) / 2), cellY = k => 1.5 * cellR(k);
const around = k => SIDES.map(([q, r]) => cellAt(cellQ(k) + q, cellR(k) + r));

// The two ways to lay cells out, each made when first looked at.
const COMBS = { honeycomb: growComb, fractal: growFractal }, combs = {};
const isComb = as => !!COMBS[as];
let comb = null;
// About how many lines one cell stands for.
const linesPerCell = plots => Math.max(15, plots.reduce((s, i) => s + size[i], 0) / Math.min(3500, Math.max(500, plots.length * 3)));

function growComb() {
  const owner = new Map(), cells = nodes.map(() => []), rim = nodes.map(() => new Set());
  const sx = new Float64Array(N), sy = new Float64Array(N);
  const plots = nodes.map((_, i) => i).filter(isPlot);
  const each = linesPerCell(plots);

  const near = new Map(plots.map(i => [i, []])), tied = new Uint8Array(N);
  for (const [a, b, n] of links) {
    const from = plotOf(a), to = plotOf(b);
    if (from !== to && near.has(from) && near.has(to)) { near.get(from).push([to, n]); near.get(to).push([from, n]); }
    const meet = common(a, b);
    if (meet === a || meet === b) continue;
    for (let end of [a, b]) { while (parent[end] !== meet) end = parent[end]; tied[end] = 1; }
  }
  // Where the things already laid that `i` deals with lie.
  const pull = i => {
    let x = 0, y = 0, n = 0;
    for (const todo = [i]; todo.length;) {
      const at = todo.pop();
      if (isFolder(at)) { todo.push(...kids[at]); continue; }
      for (const [other, times] of near.get(at)) if (cells[other].length && !within(other, i)) {
        x += times * sx[other] / cells[other].length; y += times * sy[other] / cells[other].length; n += times;
      }
    }
    return n ? [x / n, y / n] : null;
  };
  const put = (k, plot) => {
    owner.set(k, plot);
    for (let i = plot; i >= 0; i = parent[i]) {
      cells[i].push(k); sx[i] += cellX(k); sy[i] += cellY(k);
      for (const n of around(k)) if (!owner.has(n)) rim[i].add(n);
    }
  };
  const free = i => { for (const k of rim[i]) if (owner.has(k)) rim[i].delete(k); return rim[i]; };
  const pulls = new Map();
  const choose = plot => {
    let from = plot;
    while (from > 0 && !cells[from].length) from = parent[from];
    const among = free(from).size ? rim[from] : free(0);
    if (!among.size) return cellAt(0, 0);
    const to = [[0, 0, .9]];
    for (let i = plot, w = 1; i > 0; i = parent[i], w *= .75) {
      if (cells[i].length) { to.push([sx[i] / cells[i].length, sy[i] / cells[i].length, w]); continue; }
      if (!pulls.has(i)) pulls.set(i, pull(i));
      if (pulls.get(i)) to.push([...pulls.get(i), .35 * w]);
    }
    let best = -1, least = Infinity;
    for (const k of among) {
      const x = cellX(k), y = cellY(k);
      let cost = 0;
      for (const [a, b, w] of to) cost += w * Math.hypot(x - a, y - b);
      // Filling a hole beats sticking out.
      for (const n of around(k)) if (owner.has(n)) cost -= .5;
      if (cost < least) { least = cost; best = k; }
    }
    return best;
  };
  (function grow(i) {
    if (!isFolder(i)) { for (let n = Math.max(1, Math.round(size[i] / each)); n--;) put(choose(i), i); return; }
    // What no neighbour deals with goes to the rim, the largest first.
    const inner = inwards[i].filter(c => tied[c]).reverse();
    inner.concat(kids[i].filter(c => !tied[c]).sort((a, b) => size[b] - size[a] || a - b)).forEach(grow);
  })(0);
  return finishComb(owner, each);
}

// What the drawing needs to know of cells once each has its owner.
function finishComb(owner, each) {
  const cells = nodes.map(() => []), sx = new Float64Array(N), sy = new Float64Array(N);
  for (const [k, plot] of owner) for (let i = plot; i >= 0; i = parent[i]) { cells[i].push(k); sx[i] += cellX(k); sy[i] += cellY(k); }

  // Bounds of every patch, its middlemost cell, and in every file the widest
  // row of cells: the room its definitions get.
  const bounds = [], heart = [], room = [];
  for (let i = 0; i < N; i++) {
    if (!cells[i].length) continue;
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity, least = Infinity;
    const mx = sx[i] / cells[i].length, my = sy[i] / cells[i].length;
    for (const k of cells[i]) {
      const x = cellX(k), y = cellY(k), off = Math.hypot(x - mx, y - my);
      x0 = Math.min(x0, x - HALF); x1 = Math.max(x1, x + HALF); y0 = Math.min(y0, y - 1); y1 = Math.max(y1, y + 1);
      if (off < least) { least = off; heart[i] = [x, y]; }
    }
    bounds[i] = [x0, y0, x1 - x0, y1 - y0];
    if (!isPlot(i)) continue;
    const mine = new Set(cells[i]);
    let most = 0;
    for (const k of cells[i]) {
      if (mine.has(k - SPAN)) continue;
      let n = 1;
      while (mine.has(k + n * SPAN)) n++;
      if (n > most) { most = n; room[i] = [cellX(k) - HALF + .06, cellY(k) - .5, 2 * HALF * n - .12, 1]; }
    }
  }

  const trace = (path, k) => {
    CORNERS.forEach(([x, y], n) => path[n ? 'lineTo' : 'moveTo'](cellX(k) + x, cellY(k) + y));
    path.closePath();
  };
  const plain = new Path2D(), borders = new Map();
  for (const [k, plot] of owner) {
    trace(plain, k);
    around(k).forEach((n, d) => {
      const other = owner.get(n);
      if (other === plot) return;
      // How deep the two part: files of one folder get the finest line.
      const level = other === undefined ? 0 : parent[plot] === parent[other] ? 4 : Math.min(3, depth[common(plot, other)]);
      if (!borders.has(level)) borders.set(level, new Path2D());
      const [a, b] = ENDS[d];
      borders.get(level).moveTo(cellX(k) + CORNERS[a][0], cellY(k) + CORNERS[a][1]);
      borders.get(level).lineTo(cellX(k) + CORNERS[b][0], cellY(k) + CORNERS[b][1]);
    });
  }
  const patches = new Map();
  // The whole of a patch, and the line around it.
  const patch = i => {
    if (!patches.has(i)) {
      const whole = new Path2D(), line = new Path2D(), mine = new Set(cells[i]);
      for (const k of cells[i]) {
        trace(whole, k);
        around(k).forEach((n, d) => {
          if (mine.has(n)) return;
          const [a, b] = ENDS[d];
          line.moveTo(cellX(k) + CORNERS[a][0], cellY(k) + CORNERS[a][1]);
          line.lineTo(cellX(k) + CORNERS[b][0], cellY(k) + CORNERS[b][1]);
        });
      }
      patches.set(i, { whole, line });
    }
    return patches.get(i);
  };
  bounds[0] ??= [0, 0, 1, 1];
  return { each, owner, cells, bounds, heart, room, trace, plain, washes: {}, borders: [...borders].sort((a, b) => b[0] - a[0]), patch, x: 0, y: 0, z: 1 };
}

// True while the honeycomb is what is drawn and `i` is laid out in cells.
const inCells = i => isComb(state.as) && (isFolder(i) || isPlot(i));

function layoutComb() {
  comb = combs[state.as] ??= COMBS[state.as]();
  const w = new Float64Array(N), h = new Float64Array(N);
  for (let i = 0; i < N; i++) {
    if (isFolder(i) || !kids[i].length) continue;
    if (isPlot(i)) { if (!comb.room[i]) continue; w[i] = comb.room[i][2]; h[i] = comb.room[i][3]; }
    wind(inwards[i], Math.max(w[i], 1e-6), Math.max(h[i] * .95, 1e-6));
    for (const c of kids[i]) { w[c] = fw[c] * w[i]; h[c] = fh[c] * h[i] * .95; }
  }
}

// The box definitions of file `i` are laid out in, on screen.
function roomOf(i) {
  const [x, y, w, h] = comb.room[i];
  return [comb.x + x * comb.z, comb.y + y * comb.z, w * comb.z, h * comb.z];
}

function projectComb(root) {
  const all = comb.bounds[0];
  comb.z = root.w / all[2]; comb.x = root.x - all[0] * comb.z; comb.y = root.y - all[1] * comb.z;
  for (let i = 0; i < N; i++) {
    if (isFolder(i) || isPlot(i)) {
      const b = comb.bounds[i];
      if (!b) { X[i] = Y[i] = -1e9; W[i] = H[i] = 0; continue; }
      X[i] = comb.x + b[0] * comb.z; Y[i] = comb.y + b[1] * comb.z; W[i] = b[2] * comb.z; H[i] = b[3] * comb.z;
    } else {
      const p = parent[i];
      place(i, ...(isPlot(p) ? roomOf(p) : [X[p], Y[p], W[p], H[p]]));
    }
  }
}

function frameComb(i, view) {
  const all = comb.bounds[0];
  const around = (x, y, w, h) => {
    const z = Math.min(view.w / w, view.h / h);
    return { x: view.x + view.w / 2 - (x + w / 2 - all[0]) * z, y: view.y + view.h / 2 - (y + h / 2 - all[1]) * z, w: all[2] * z, h: all[3] * z };
  };
  const plot = plotOf(i);
  if (isFolder(i) || i === plot) return around(...((kids[i].length && comb.room[i]) || comb.bounds[i] || all));
  // Headers keep their size on screen, so a box inside a file is closed in on.
  let to = around(...comb.room[plot]);
  for (let n = 0; n < 6; n++) {
    projectComb(to);
    to = around((X[i] - comb.x) / comb.z, (Y[i] - comb.y) / comb.z, Math.max(W[i], 1e-6) / comb.z, Math.max(H[i], 1e-6) / comb.z);
  }
  return to;
}

// Is there room on screen to show what `i` holds?
function roomyComb(i) {
  if (isFolder(i)) return within(state.focus, i) || 1.8 * Math.sqrt(comb.cells[i].length) * comb.z >= 190;
  const [, , w, h] = isPlot(i) ? roomOf(i) : [0, 0, W[i], H[i]];
  return Math.min(w, h * 1.4) >= 118;
}

function plotAt(px, py) {
  const x = (px - comb.x) / comb.z, y = (py - comb.y) / comb.z, r = Math.round(y / 1.5), q = Math.round(x / (2 * HALF) - r / 2);
  let best = -1, least = Infinity;
  for (const k of [cellAt(q, r), ...around(cellAt(q, r))]) {
    const off = Math.hypot(cellX(k) - x, cellY(k) - y);
    if (off < least) { least = off; best = k; }
  }
  return least <= 1 ? comb.owner.get(best) ?? -1 : -1;
}

function hitComb(px, py) {
  const plot = plotAt(px, py);
  if (plot < 0) return 0;
  for (const i of chain(plot)) if (!opened[i]) return i;
  let found = plot;
  for (const todo = [...kids[plot]]; todo.length;) {
    const i = todo.pop();
    if (px < X[i] || py < Y[i] || px > X[i] + W[i] || py > Y[i] + H[i]) continue;
    found = i;
    if (opened[i]) todo.push(...kids[i]);
  }
  return found;
}

function underComb() {
  const plot = plotAt(view.w / 2, view.h / 2);
  let at = 0;
  if (plot >= 0) for (const i of chain(plot)) {
    const [x, y, w, h] = isPlot(i) && kids[i].length ? roomOf(i) : [X[i], Y[i], W[i], H[i]];
    const seen = (Math.min(view.w, x + w) - Math.max(0, x)) * (Math.min(view.h, y + h) - Math.max(0, y));
    if (i && (!kids[i].length || seen < view.w * view.h * .5)) break;
    at = i;
  }
  return at;
}

// Draws in cell radii; `put` gets a way to turn pixels into them.
function inComb(put) {
  ctx.save();
  ctx.translate(comb.x, comb.y);
  ctx.scale(comb.z, comb.z);
  ctx.lineCap = ctx.lineJoin = 'round';
  put(px => px / comb.z);
  ctx.restore();
}

function drawComb() {
  inComb(px => {
    ctx.fillStyle = color.leaf;
    ctx.fill(comb.plain);
    for (const [paint, strength, cells] of washes()) {
      ctx.fillStyle = color[paint];
      ctx.globalAlpha = strength;
      ctx.fill(cells);
    }
    if (marks) for (let i = 0; i < N; i++) {
      if (!isPlot(i) || !marks[i] || !comb.cells[i].length) continue;
      ctx.fillStyle = state.concept >= 0 ? color.concept : color.note;
      ctx.globalAlpha = opened[i] ? .14 : state.concept >= 0 ? .4 + .5 * Math.sqrt(marks[i] / most()) : .55;
      ctx.fill(comb.patch(i).whole);
    }
    ctx.globalAlpha = .45;
    ctx.strokeStyle = color.bg;
    ctx.lineWidth = px(.7);
    ctx.stroke(comb.plain);
    ctx.globalAlpha = 1;
    for (const [level, path] of comb.borders) {
      ctx.lineWidth = Math.max(px([1.5, 1.5, 1.2, 1, .8][level]), Math.min(px(12), [.9, .7, .45, .3, .1][level]));
      ctx.stroke(path);
    }
    const home = state.concept >= 0 ? concepts[state.concept].home : -1;
    if (valid(home) && inCells(home)) {
      ctx.strokeStyle = color.concept;
      ctx.lineWidth = px(3);
      ctx.stroke(comb.patch(home).line);
    }
  });
}
// The cells of one colour and strength are filled at once.
function washes() {
  return comb.washes[state.lens] ??= (() => {
    const steps = new Map();
    for (const [k, plot] of comb.owner) {
      const wash = tint(plot);
      if (!wash) continue;
      const strength = Math.round(wash[1] * 12) / 12, key = wash[0] + strength;
      if (!steps.has(key)) steps.set(key, [wash[0], strength, new Path2D()]);
      comb.trace(steps.get(key)[2], k);
    }
    return [...steps.values()];
  })();
}
const most = () => {
  let top = 1;
  for (let i = 0; i < N; i++) if (isPlot(i)) top = Math.max(top, marks[i]);
  return top;
};

// Names of patches, folders first and large before small; one that would cover
// another is left out.
function nameComb() {
  const taken = [], order = [];
  // A folder whose code lies in several combs has no one place for its name.
  const spread = i => state.as === 'fractal' && isFolder(i) && partOf[i] < 0;
  for (let i = 1; i < N; i++) if (inCells(i) && comb.cells[i].length && cull(i) && !spread(i)) order.push(i);
  order.sort((a, b) => isFolder(b) - isFolder(a) || comb.cells[b].length - comb.cells[a].length);
  ctx.textBaseline = 'middle';
  ctx.lineJoin = 'round';
  for (const i of order) {
    const file = isPlot(i), wide = 1.9 * Math.sqrt(comb.cells[i].length) * comb.z;
    // Every comb has a name, however small it is.
    const whole = state.as === 'fractal' && lean.parts[partOf[i]]?.at === i;
    if (wide < 26 && !whole) continue;
    const high = file ? 11 : Math.max(11, Math.min(19, wide / 9));
    ctx.font = `${file ? 400 : 600} ${Math.round(high)}px ${file ? font.mono : font.sans}`;
    const count = state.concept >= 0 && marks[i] && !opened[i] ? ' ' + marks[i] : '';
    let text = nodes[i].name + count, [x, y] = middle(i);
    if (file && opened[i]) {
      const [rx, ry, rw] = roomOf(i);
      text = trim(text, rw - 12); x = rx + 6 + measure(text) / 2; y = ry + HEAD / 2 + 1;
    } else if (measure(text) > wide * (file ? .95 : 1.35) && !whole) continue;
    const w = measure(text) / 2 + 3, h = high * .7;
    if (!text || taken.some(t => x - w < t[2] && x + w > t[0] && y - h < t[3] && y + h > t[1])) continue;
    taken.push([x - w, y - h, x + w, y + h]);
    ctx.lineWidth = 3.5;
    ctx.strokeStyle = color.bg;
    ctx.strokeText(text, x - w + 3, y);
    ctx.fillStyle = marks && !marks[i] ? color.faint : file ? color.dim : color.text;
    ctx.fillText(text, x - w + 3, y);
  }
}
