// Circuit: the parts are chips on a board, in rows by the engine's step, so a
// chip stands above what it is built on. Every link is drawn. All links into one
// chip share one trace (a bus) that ends in an arrow on that chip.
(function () {
  const NS = SVG;

  function draw(root, sketch, { W, H, dark, pick, hover }) {
    root.textContent = '';
    const P = sketch.parts, L = sketch.links, N = P.length;
    const ink = dark
      ? { bg: '#101214', chip: '#1c2227', rim: '#7d8d99', text: '#eef1f3', dim: '#9aa6af', wire: '#6fa8b8', ring: '#b3a0ea', pin: '#aab7c0', grid: '#1b2024' }
      : { bg: '#fbfaf7', chip: '#ffffff', rim: '#44545f', text: '#161b20', dim: '#59656e', wire: '#2f6f80', ring: '#6f52b5', pin: '#44545f', grid: '#ece9e2' };
    const font = '-apple-system, BlinkMacSystemFont, sans-serif';
    const el = (tag, at, up) => {
      const e = document.createElementNS(NS, tag);
      for (const k in at) e.setAttribute(k, at[k]);
      if (up) up.appendChild(e);
      return e;
    };
    const svg = el('svg', { width: W, height: H, viewBox: `0 0 ${W} ${H}`, 'font-family': font }, root);
    el('rect', { width: W, height: H, fill: ink.bg }, svg);
    const ruler = document.createElement('canvas').getContext('2d');
    const textW = (s, size, weight) => { ruler.font = `${weight || 400} ${size}px ${font}`; return ruler.measureText(s).width; };
    const say = (s, x, y, at, up) => { const t = el('text', Object.assign({ x, y, fill: ink.text, 'font-size': 12 }, at), up || svg); t.textContent = s; return t; };

    // ---- words on each chip
    const big = N <= 16;
    const fName = big ? 14 : 12.5, fSub = 11;
    const sup = p => {
      let best = null;
      for (const q of P) if (q !== p && q.path && p.path && p.path.startsWith(q.path + '/') && (!best || q.path.length > best.path.length)) best = q;
      return best;
    };
    const linked = P.filter(p => p.uses.length + p.usedBy.length);
    const loose = P.filter(p => !(p.uses.length + p.usedBy.length));
    const out = P.map(() => []), inn = P.map(() => []);
    L.forEach((l, k) => { out[l.from].push(k); inn[l.to].push(k); });

    // ---- rows: one per step; a row too wide for the board is split in two or more
    const steps = [...new Set(linked.map(p => p.step))].sort((a, b) => a - b);
    const rowOf = new Array(N).fill(-1);
    const node = P.map(p => {
      const up = sup(p);
      const files = p.files + (p.files === 1 ? ' file' : ' files');
      const lines = [];
      if (p.usedBy.length) lines.push('used by ' + p.usedBy.length + (p.usedBy.length === 1 ? ' part' : ' parts'));
      lines.push(p.circled ? (p.files === 1 ? '1 file, in a circle' : files + ', ' + p.circled + ' in a circle') : files);
      if (up && lines.length < 2) lines.push('inside ' + up.name);
      const w = Math.max(textW(p.name, fName, 600), ...lines.map(s => textW(s, fSub))) + 22;
      return { p: p.i, name: p.name, lines, w: Math.ceil(Math.max(w, 78, 12 + 7 * Math.max(out[p.i].length, 1))), inCircle: p.circle !== null && p.circle !== undefined && p.circle >= 0 };
    });
    if (steps_count() > 9) for (const d of node) d.w = Math.max(d.w, Math.ceil(textW(d.lines.join(' · '), fSub) + 22));
    function steps_count() { return new Set(linked.map(p => p.step)).size; }
    const chipH = 16 + fName + fSub * Math.max(1, ...linked.map(p => node[p.i].lines.length)) * 1.2;
    const usable = W - 110;
    const rows = [];
    for (const s of steps) {
      const here = linked.filter(p => p.step === s).map(p => p.i);
      const wide = here.reduce((t, i) => t + node[i].w + 16, 0);
      const k = Math.max(1, Math.ceil(wide / (usable * .9)));
      const chunk = Array.from({ length: k }, () => []);
      here.forEach((i, j) => chunk[j % k].push(i));
      for (const c of chunk) { c.forEach(i => { rowOf[i] = rows.length; }); rows.push(c.map(i => node[i])); }
    }
    const R = rows.length;

    // ---- nets: one bus per used part and per way (down, or up to a part above)
    const nets = new Map();
    L.forEach((l, k) => {
      const down = rowOf[l.from] < rowOf[l.to];
      const circ = !!l.circular;
      const key = l.to + (down ? 'd' : 'u') + (circ ? 'c' : '');
      if (!nets.has(key)) nets.set(key, { to: l.to, down, circ, from: [], links: [], lane: {} });
      const n = nets.get(key);
      n.from.push(l.from); n.links.push(k);
    });
    const netList = [...nets.values()];
    // channel c lies above row c (0..R)
    for (const n of netList) {
      const t = rowOf[n.to];
      n.end = n.down ? t : t + 1;                       // channel where the bus reaches its part
      n.taps = n.from.map(f => ({ f, ch: n.down ? rowOf[f] + 1 : (rowOf[f] === t ? t + 1 : rowOf[f]) }));
      n.lo = Math.min(n.end, ...n.taps.map(a => a.ch));
      n.hi = Math.max(n.end, ...n.taps.map(a => a.ch));
      for (let r = n.lo; r < n.hi; r++) {                // a lane through each row passed
        const d = { net: n, w: 7, lane: true };
        n.lane[r] = d; rows[r].push(d);
      }
    }

    // ---- order within rows, then x
    const neighbours = new Map();
    const tie = (a, b, w) => {
      if (!neighbours.has(a)) neighbours.set(a, []);
      if (!neighbours.has(b)) neighbours.set(b, []);
      neighbours.get(a).push([b, w]); neighbours.get(b).push([a, w]);
    };
    for (const n of netList) {
      const lanes = Object.keys(n.lane).map(Number).sort((a, b) => a - b).map(r => n.lane[r]);
      for (let i = 1; i < lanes.length; i++) tie(lanes[i - 1], lanes[i], 4);
      const T = node[n.to];
      if (lanes.length) tie(T, n.down ? lanes[lanes.length - 1] : lanes[0], 2);
      for (const a of n.taps) {
        const S = node[a.f];
        const near = [n.lane[a.ch], n.lane[a.ch - 1]].filter(Boolean);
        if (near.length) near.forEach(d => tie(S, d, 1)); else tie(S, T, 2);
      }
    }
    const pos = new Map();
    const index = () => rows.forEach(r => { let x = 0; const gap = 14; const total = r.reduce((s, d) => s + d.w + gap, -gap); r.forEach(d => { pos.set(d, x + d.w / 2 - total / 2); x += d.w + gap; }); });
    index();
    for (let pass = 0; pass < 24; pass++) {
      const order = pass % 2 ? rows.slice().reverse() : rows;
      for (const r of order) {
        const score = new Map(r.map(d => {
          const ns = neighbours.get(d) || [];
          let s = 0, w = 0;
          for (const [o, k] of ns) { s += pos.get(o) * k; w += k; }
          return [d, w ? s / w : pos.get(d)];
        }));
        r.sort((a, b) => score.get(a) - score.get(b));
        index();
      }
    }
    // Nearest places to what is wanted that keep the order and the gaps.
    const room = (a, b) => (a.lane && b.lane ? 8 : a.lane || b.lane ? 16 : 48);
    // A long thin chain of steps is laid as a staircase, so that every bus gets its own column.
    const stair = R >= 8 && linked.length / R < 1.6;
    const home = new Map();
    if (stair) {
      const dx = Math.min(84, (usable - 190) / (R - 1));
      rows.forEach((r, k) => {
        const chips = r.filter(d => !d.lane);
        chips.forEach((d, j) => home.set(d, (k - (R - 1) / 2) * dx + (j - (chips.length - 1) / 2) * 170));
      });
      for (const [d, x] of home) pos.set(d, x);
    }
    const wanted = d => {
      if (stair) return d.lane ? home.get(node[d.net.to]) + (d.net.down ? -14 : 30) : home.get(d);
      const ns = neighbours.get(d) || [];
      let s = 0, w = 0;
      for (const [o, k] of ns) { s += pos.get(o) * k; w += k; }
      return w ? s / w : pos.get(d);
    };
    const fit = (r, want) => {
      const off = [0];
      for (let i = 1; i < r.length; i++) off[i] = off[i - 1] + (r[i - 1].w + r[i].w) / 2 + room(r[i - 1], r[i]);
      const blocks = [];
      r.forEach((d, i) => {
        let b = { sum: (want[i] - off[i]) * (d.lane ? 1 : 2), w: d.lane ? 1 : 2, n: 1 };
        while (blocks.length && blocks[blocks.length - 1].sum / blocks[blocks.length - 1].w >= b.sum / b.w) {
          const a = blocks.pop(); b = { sum: a.sum + b.sum, w: a.w + b.w, n: a.n + b.n };
        }
        blocks.push(b);
      });
      const res = [];
      for (const b of blocks) for (let k = 0; k < b.n; k++) res.push(b.sum / b.w + off[res.length]);
      // stay on the board
      const half = usable / 2;
      for (let i = 0; i < r.length; i++) res[i] = Math.max(res[i], i ? res[i - 1] + off[i] - off[i - 1] : -half + r[0].w / 2);
      for (let i = r.length - 1; i >= 0; i--) res[i] = Math.min(res[i], i < r.length - 1 ? res[i + 1] - (off[i + 1] - off[i]) : half - r[i].w / 2);
      return res;
    };
    for (const r of rows) {
      const need = r.reduce((s, d, i) => s + d.w + (i ? room(r[i - 1], d) : 0), 0);
      r.squeeze = Math.min(1, usable / need);
    }
    for (let pass = 0; pass < 30; pass++) {
      const order = pass % 2 ? rows.slice().reverse() : rows;
      for (const r of order) {
        if (stair) r.sort((a, b) => wanted(a) - wanted(b));
        const want = r.map(wanted);
        const got = fit(r, want);
        r.forEach((d, i) => pos.set(d, got[i] * (r.squeeze < 1 ? r.squeeze : 1)));
      }
    }
    // middle the whole board
    let lo = Infinity, hi = -Infinity;
    for (const r of rows) for (const d of r) { lo = Math.min(lo, pos.get(d) - d.w / 2); hi = Math.max(hi, pos.get(d) + d.w / 2); }
    const cx = 70 + usable / 2 - (lo + hi) / 2;
    const X = d => cx + pos.get(d);

    // ---- pins
    const topPins = P.map(() => []), botPins = P.map(() => []);
    for (const n of netList) {
      const T = n.to;
      (n.down ? topPins : botPins)[T].push({ net: n, into: true });
      for (const a of n.taps) {
        const below = n.down || rowOf[a.f] === rowOf[T];
        (below ? botPins : topPins)[a.f].push({ net: n, tap: a });
      }
    }
    for (const list of [topPins, botPins]) list.forEach((pins, i) => {
      if (!pins.length) return;
      const T = node[i];
      const aim = q => {
        const n = q.net, ch = q.tap ? q.tap.ch : n.end;
        const d = n.lane[ch] || n.lane[ch - 1];
        if (d) return X(d);
        return q.into ? n.taps.reduce((s, a) => s + X(node[a.f]), 0) / n.taps.length : X(node[n.to]);
      };
      pins.sort((a, b) => aim(a) - aim(b));
      const span = T.w - 14, step = Math.min(16, span / pins.length);
      // the two edges are offset a little, so their verticals do not run into one another
      const shift = list === topPins ? -1.7 : 1.7;
      pins.forEach((q, k) => {
        const x = X(T) + (k - (pins.length - 1) / 2) * step + shift;
        if (q.into) q.net.inX = x; else q.tap.x = x;
      });
    });

    // ---- tracks in every channel
    const chans = [];
    for (let c = 0; c <= R; c++) {
      const segs = [];
      for (const n of netList) {
        if (c < n.lo || c > n.hi) continue;
        const above = [], below = [];
        if (n.lane[c - 1]) above.push(X(n.lane[c - 1]));
        if (n.lane[c]) below.push(X(n.lane[c]));
        for (const a of n.taps) if (a.ch === c) ((n.down || rowOf[a.f] === rowOf[n.to]) ? above : below).push(a.x);
        if (n.end === c) (n.down ? below : above).push(n.inX);
        const all = above.concat(below);
        if (!all.length) continue;
        segs.push({ n, above, below, a: Math.min(...all), b: Math.max(...all) });
      }
      const inside = (xs, s) => xs.reduce((t, x) => t + (x > s.a + 1 && x < s.b - 1 ? 1 : 0), 0);
      const cost = (up, dn) => inside(dn.above, up) + inside(up.below, dn);
      segs.sort((p, q) => (p.b - p.a) - (q.b - q.a));
      const order = [];
      for (const s of segs) {
        let best = 0, at = Infinity, run = order.reduce((t, o) => t + cost(s, o), 0);
        for (let i = 0; i <= order.length; i++) {
          if (run < at) { at = run; best = i; }
          if (i < order.length) run += cost(order[i], s) - cost(s, order[i]);
        }
        order.splice(best, 0, s);
      }
      let tracks = 0;
      order.forEach((s, i) => {
        let t = 0;
        for (let j = 0; j < i; j++) { const o = order[j]; if (o.a < s.b + 8 && s.a < o.b + 8) t = Math.max(t, o.t + 1); }
        s.t = t; tracks = Math.max(tracks, t + 1);
      });
      chans.push({ segs: order, tracks });
    }

    // ---- heights: share the page between chips and channels
    const HEAD = 62, FOOT = loose.length ? 92 : 30;
    const avail = H - HEAD - FOOT;
    let chip = chipH;
    const inner = chans.map((c, i) => (i === 0 || i === R ? (c.tracks ? 1 : 0) : 1));
    const pads = chans.reduce((s, c, i) => s + (inner[i] ? 1 : 0), 0);
    const tracks = chans.reduce((s, c) => s + Math.max(0, c.tracks - 1), 0);
    let pitch = 8, pad = 17;
    let need = R * chip + pads * 2 * pad + tracks * pitch;
    if (need > avail) {
      pad = 8;
      pitch = Math.min(8, (avail - R * chip - pads * 2 * pad) / (tracks || 1));
      if (pitch < 4) {                                   // shorter chips before thinner spacing
        chip = fName + fSub + 9; pad = 5;
        pitch = Math.max(1.6, Math.min(4, (avail - R * chip - pads * 2 * pad) / (tracks || 1)));
      }
      need = R * chip + pads * 2 * pad + tracks * pitch;
    }
    let extra = Math.max(0, avail - need) / (pads || 1);
    extra = Math.min(extra, 74);
    let y = HEAD + Math.max(0, avail - need - extra * pads) / 2;
    const rowY = [], chanY = [];
    for (let c = 0; c <= R; c++) {
      const ch = chans[c];
      const h = inner[c] ? 2 * pad + Math.max(0, ch.tracks - 1) * pitch + extra : 0;
      const first = y + (h - Math.max(0, ch.tracks - 1) * pitch) / 2;
      chanY.push(t => first + t * pitch);
      y += h;
      if (c < R) { rowY.push(y); y += chip; }
    }
    const bottomOfBoard = y;

    // ---- traces
    const maxCount = Math.max(1, ...L.map(l => l.count));
    const thin = pitch < 3 ? .55 : pitch < 5 ? .7 : 1;
    const width = n => {
      const c = n.links.reduce((s, k) => s + L[k].count, 0);
      return (1.2 + 1.8 * Math.min(1, Math.sqrt(c / Math.max(60, maxCount)))) * thin;
    };
    const chamfer = (pts, r) => {
      let d = `M${pts[0][0].toFixed(1)} ${pts[0][1].toFixed(1)}`;
      for (let i = 1; i < pts.length - 1; i++) {
        const [ax, ay] = pts[i - 1], [bx, by] = pts[i], [ex, ey] = pts[i + 1];
        const l1 = Math.hypot(bx - ax, by - ay), l2 = Math.hypot(ex - bx, ey - by);
        const k = Math.min(r, l1 / 2, l2 / 2);
        if (!k) continue;
        d += `L${(bx - (bx - ax) / l1 * k).toFixed(1)} ${(by - (by - ay) / l1 * k).toFixed(1)}L${(bx + (ex - bx) / l2 * k).toFixed(1)} ${(by + (ey - by) / l2 * k).toFixed(1)}`;
      }
      const z = pts[pts.length - 1];
      return d + `L${z[0].toFixed(1)} ${z[1].toFixed(1)}`;
    };
    const wireLayer = el('g', { fill: 'none', 'stroke-linejoin': 'round' }, svg);
    netList.sort((a, b) => (b.hi - b.lo) - (a.hi - a.lo) || a.to - b.to);
    for (const n of netList) {
      const col = n.circ ? ink.ring : ink.wire, w = width(n);
      const g = el('g', {}, wireLayer);
      n.g = g;
      const track = c => chanY[c](chans[c].segs.find(s => s.n === n).t);
      const edge = (i, top) => rowY[rowOf[i]] + (top ? 0 : chip);
      const TX = n.inX, TY = edge(n.to, n.down);
      const tip = n.down ? -1 : 1;                       // from the part's edge back into the channel
      const paths = [];
      const dots = [];
      for (const a of n.taps) {
        const below = n.down || rowOf[a.f] === rowOf[n.to];
        const pts = [[a.x, edge(a.f, !below)], [a.x, track(a.ch)]];
        const step = a.ch < n.end ? 1 : -1;
        let x = a.x;
        for (let c = a.ch; c !== n.end; c += step) {
          const lane = n.lane[step > 0 ? c : c - 1];
          const lx = X(lane);
          pts.push([lx, track(c)], [lx, track(c + step)]);
          x = lx;
        }
        pts.push([TX, track(n.end)], [TX, TY + tip * 6]);
        paths.push(chamfer(pts, 5));
      }
      for (const d of paths) el('path', { d, stroke: ink.bg, 'stroke-width': w + Math.min(2.6, pitch * .5) }, g);
      for (const d of paths) el('path', { d, stroke: col, 'stroke-width': w }, g);
      // dots where traces join
      for (let c = n.lo; c <= n.hi; c++) {
        const s = chans[c].segs.find(q => q.n === n);
        if (!s) continue;
        const xs = s.above.concat(s.below);
        for (const x of new Set(xs)) if (x > s.a + 2 && x < s.b - 2) el('circle', { cx: x, cy: chanY[c](s.t), r: Math.max(1.8, w * .9), fill: col }, g);
      }
      const aw = 4.5 + w * .5;
      el('path', { d: `M${TX} ${TY}L${TX - aw} ${TY + tip * 9}L${TX + aw} ${TY + tip * 9}Z`, fill: col, stroke: ink.bg, 'stroke-width': 1 }, g);
    }

    // ---- chips
    const chipG = [];
    const drawChip = (d, x, y, h) => {
      const i = d.p;
      const g = el('g', { tabindex: 0, role: 'button', 'aria-label': d.name, style: 'cursor:pointer;outline:none' }, svg);
      const left = x - d.w / 2;
      const col = d.inCircle ? ink.ring : ink.rim;
      // side pins, as on a package
      for (let k = 0; k < 3; k++) {
        const py = y + h * (k + 1) / 4;
        el('path', { d: `M${left - 4} ${py}h4M${left + d.w} ${py}h4`, stroke: ink.pin, 'stroke-width': 1.6 }, g);
      }
      el('rect', { x: left, y, width: d.w, height: h, rx: 4, fill: ink.chip, stroke: col, 'stroke-width': d.inCircle ? 1.6 : 1.2 }, g);
      if (d.inCircle) el('rect', { x: left + 3, y: y + 3, width: d.w - 6, height: h - 6, rx: 2, fill: 'none', stroke: col, 'stroke-width': .8 }, g);
      // pin-one dot
      el('circle', { cx: left + 7.5, cy: y + 7.5, r: 1.6, fill: ink.pin }, g);
      const short = h < fName + fSub * 2.4 + 8;
      const lines = !short ? d.lines.slice(0, 2) : textW(d.lines.join(' · '), fSub) + 16 <= d.w ? [d.lines.join(' · ')] : d.lines.slice(0, 1);
      const block = fName + lines.length * fSub * 1.22;
      let ty = y + (h - block) / 2 + fName * .82;
      say(d.name, x, ty, { 'text-anchor': 'middle', 'font-size': fName, 'font-weight': 600 }, g);
      for (const s of lines) { ty += fSub * 1.25; say(s, x, ty, { 'text-anchor': 'middle', 'font-size': fSub, fill: ink.dim }, g); }
      const p = P[i];
      el('title', {}, g).textContent = `${p.path || p.name}\nuses: ${out[i].map(k => P[L[k].to].name + (L[k].circular ? ' (circular link)' : '')).join(', ') || 'nothing shown'}\nused by: ${inn[i].map(k => P[L[k].from].name + (L[k].circular ? ' (circular link)' : '')).join(', ') || 'nothing shown'}` +
        (sup(p) ? '\ninside ' + sup(p).name : '');
      const on = () => {
        const near = new Set([i]);
        for (const n of netList) {
          const mine = n.to === i || n.from.includes(i);
          n.g.setAttribute('opacity', mine ? 1 : .08);
          if (n.to === i) n.from.forEach(f => near.add(f));
          if (n.from.includes(i)) near.add(n.to);
        }
        chipG.forEach(([j, e]) => e.setAttribute('opacity', near.has(j) ? 1 : .3));
        hover(i);
      };
      const off = () => { netList.forEach(n => n.g.setAttribute('opacity', 1)); chipG.forEach(([, e]) => e.setAttribute('opacity', 1)); hover(-1); };
      g.addEventListener('mouseenter', on); g.addEventListener('mouseleave', off);
      g.addEventListener('focus', on); g.addEventListener('blur', off);
      g.addEventListener('click', () => pick(i));
      g.addEventListener('keydown', e => { if (e.key === 'Enter') pick(i); });
      chipG.push([i, g]);
    };
    rows.forEach((r, k) => r.forEach(d => { if (!d.lane) drawChip(d, X(d), rowY[k], chip); }));

    if (loose.length) {
      const top = H - 66;
      say(loose.length === 1 ? 'No link to other parts' : 'No links to other parts', 24, top - 8, { fill: ink.dim });
      let x = 24;
      const shown = [];
      for (const p of loose) {
        const d = node[p.i];
        if (x + d.w > W - 130) break;
        drawChip(d, x + d.w / 2, top, Math.min(chipH, 46)); x += d.w + 18; shown.push(p);
      }
      if (shown.length < loose.length) say(`and ${loose.length - shown.length} more`, x, top + 26, { fill: ink.dim });
    }

    // ---- which way is up
    if (R > 1) {
      const y0 = rowY[0] + 4, y1 = Math.min(bottomOfBoard, rowY[R - 1] + chip) - 4;
      el('path', { d: `M28 ${y0}V${y1}M23 ${y1 - 8}L28 ${y1}L33 ${y1 - 8}`, stroke: ink.dim, 'stroke-width': 1.2, fill: 'none' }, svg);
      const t = say('each chip uses chips further down', 0, 0, { 'text-anchor': 'middle', fill: ink.dim }, svg);
      t.setAttribute('transform', `translate(18 ${(y0 + y1) / 2}) rotate(-90)`);
    }

    // ---- heading
    const F = sketch.files;
    say(sketch.name, 24, 28, { 'font-size': 18, 'font-weight': 600 });
    say(F.inCircles ? `${F.inCircles} of ${F.all} files are in a circle` : `No file is in a circle`, 24, 47, { fill: ink.dim, 'font-size': 13 });
    // the key, drawn with the same marks
    let kx = W - 24;
    const key = (text, col, arrow) => {
      const w = textW(text, 12);
      kx -= w;
      say(text, kx, 29, { fill: ink.dim });
      kx -= 36;
      if (arrow) el('path', { d: `M${kx} 25h22M${kx + 20} 21l7 4l-7 4`, stroke: col, 'stroke-width': 2, fill: 'none' }, svg);
      else el('path', { d: `M${kx} 25h27`, stroke: col, 'stroke-width': 2.4 }, svg);
      kx -= 22;
    };
    if (L.some(l => l.circular)) key('circular link (parts with a double edge)', ink.ring);
    key('arrow points at the part being used', ink.wire, true);
    if (netList.some(n => !n.down)) say('A trace entering a chip from below comes from a chip lower down.', W - 24, 47, { 'text-anchor': 'end', fill: ink.dim });
  }

  drawings.push({ id: 'circuit', name: 'Circuit', says: 'Each chip is a part. Follow a trace to the arrow: what it uses.', draw });
})();
