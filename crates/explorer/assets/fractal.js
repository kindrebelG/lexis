// The honeycomb once more, with every part a comb of its own: what the part is
// built on in its middle, and what does its I/O on its rim, in whichever folder
// that lies. The combs settle in the same way around what the rest is built on.
function growFractal() {
  const plots = nodes.map((_, i) => i).filter(isPlot), each = linesPerCell(plots);
  const members = new Map(), users = new Map(plots.map(i => [i, new Set()]));
  for (const i of plots) members.set(partOf[i], [...(members.get(partOf[i]) || []), i]);
  for (const [a, b] of links) {
    const from = plotOf(a), to = plotOf(b);
    if (from !== to && users.has(to) && users.has(from) && partOf[from] === partOf[to]) users.get(to).add(from);
  }
  // How many files of the part come to `i`, directly or through others.
  const rests = i => {
    const met = new Set([i]);
    for (const at of met) users.get(at).forEach(n => met.add(n));
    return met.size;
  };

  const grown = [...members].map(([part, files]) => {
    const weight = new Map(files.map(i => [i, rests(i)]));
    files.sort((a, b) => !!nodes[a].outside - !!nodes[b].outside || weight.get(b) - weight.get(a) || size[b] - size[a] || a - b);
    const own = new Map(), rim = new Set([cellAt(0, 0)]);
    for (const i of files) {
      let x = 0, y = 0, n = 0;
      for (let left = Math.max(1, Math.round(size[i] / each)); left--;) {
        let best = -1, least = Infinity;
        for (const k of rim) {
          const cx = cellX(k), cy = cellY(k);
          let cost = Math.hypot(cx, cy) + (n ? .6 * Math.hypot(cx - x / n, cy - y / n) : 0);
          for (const side of around(k)) if (own.has(side)) cost -= own.get(side) === i ? .6 : .25;
          if (cost < least) { least = cost; best = k; }
        }
        own.set(best, i);
        rim.delete(best);
        for (const side of around(best)) if (!own.has(side)) rim.add(side);
        x += cellX(best); y += cellY(best); n++;
      }
    }
    const reach = 1 + Math.max(...[...own.keys()].map(k => Math.hypot(cellX(k), cellY(k))));
    return { part, own, reach, step: lean.parts[part]?.step ?? -1, used: new Set(lean.uses.filter(u => u[1] === part).map(u => u[0])).size };
  });

  // The furthest in first. Each then takes the free place nearest to the middle
  // and to the parts it deals with.
  grown.sort((a, b) => b.step - a.step || b.used - a.used || b.own.size - a.own.size || a.part - b.part);
  const laid = [], owner = new Map(), near = new Set(), tie = new Map();
  for (const [a, b, n] of lean.uses) for (const [from, to] of [[a, b], [b, a]]) tie.set(from + '>' + to, (tie.get(from + '>' + to) || 0) + n);
  for (const g of grown) {
    const keys = [...g.own.keys()], edge = keys.filter(k => around(k).some(n => !g.own.has(n)));
    const far = laid.length ? Math.max(...laid.map(l => Math.hypot(l.x, l.y) + l.reach)) + g.reach + 2 : 0;
    const drawn = laid.map(l => [l.x, l.y, tie.get(g.part + '>' + l.part) || 0]).filter(l => l[2]), all = drawn.reduce((s, l) => s + l[2], 0);
    const places = [];
    for (let r = -Math.ceil(far / 1.5); r <= far / 1.5; r++) for (let q = -Math.ceil(far / HALF); q <= far / HALF; q++) {
      const x = 2 * HALF * (q + r / 2), y = 1.5 * r;
      if (Math.hypot(x, y) > far) continue;
      // A screen is wider than high.
      let cost = Math.hypot(x, 1.35 * y);
      for (const [lx, ly, n] of drawn) cost += .35 * n / all * Math.hypot(x - lx, y - ly);
      places.push([cost, q, r, x, y]);
    }
    places.sort((a, b) => a[0] - b[0]);
    // One empty cell is left between two combs.
    const fits = ([, q, r, x, y]) => {
      const close = laid.filter(l => Math.hypot(x - l.x, y - l.y) < l.reach + g.reach + 2);
      return !close.length || (close.every(l => Math.hypot(x - l.x, y - l.y) > Math.max(l.reach, g.reach) * .8) && edge.every(k => !near.has(cellAt(cellQ(k) + q, cellR(k) + r))));
    };
    const [, q, r, x, y] = places.find(fits) || [0, 0, 0, 0, 0];
    laid.push({ part: g.part, reach: g.reach, x, y });
    for (const [k, i] of g.own) {
      const at = cellAt(cellQ(k) + q, cellR(k) + r);
      owner.set(at, i);
      near.add(at);
      around(at).forEach(n => near.add(n));
    }
  }
  return finishComb(owner, each);
}
