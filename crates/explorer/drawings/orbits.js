// The project as orbits: a part's ring is the engine's step, so what is built on
// lies inward of what uses it. Every line is a use, thick where it leaves and
// pointed where it arrives. Only places and courses are worked out here.
(() => {
  const NS = SVG;
  const SERIF = "'Iowan Old Style','Palatino',Georgia,serif";
  const list = (a, m) => a.length > m ? `${a.slice(0, m).join(', ')} and ${a.length - m} more` : a.length < 2 ? a.join('') : `${a.slice(0, -1).join(', ')} and ${a[a.length - 1]}`;
  const turn = d => Math.atan2(Math.sin(d), Math.cos(d));

  function draw(root, sketch, { W, H, dark, pick, hover }) {
    const C = dark
      ? { bg: '#101214', band: ['#191c20', '#141619'], rim: '#292e35', ink: '#e8e6e1', soft: '#969da5', line: '#8894ab', dot: '#c6cdd9', core: '#e8b04e', loop: '#b3a0ea' }
      : { bg: '#fbfaf7', band: ['#f0ede4', '#f7f5ef'], rim: '#e1ddd2', ink: '#1f2329', soft: '#676b73', line: '#6f7a90', dot: '#39465c', core: '#d8981f', loop: '#6f52b5' };
    const svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('width', W); svg.setAttribute('height', H); svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
    root.replaceChildren(svg);
    const put = (into, tag, attrs, text) => {
      const e = document.createElementNS(NS, tag);
      for (const k in attrs) e.setAttribute(k, attrs[k]);
      if (text !== undefined) e.textContent = text;
      into.append(e); return e;
    };
    const ruler = document.createElement('canvas').getContext('2d');
    const wide = (t, size) => { ruler.font = `${size}px ${SERIF}`; return ruler.measureText(t).width; };
    const halo = { stroke: C.bg, 'stroke-width': 3.5, 'paint-order': 'stroke', 'stroke-linejoin': 'round' };
    const word = (into, x, y, t, size, o) => put(into, 'text', Object.assign({ x, y, 'font-family': SERIF, 'font-size': size, fill: C.ink }, o), t);
    const soft = { fill: C.soft, 'font-style': 'italic' };
    put(svg, 'rect', { width: W, height: H, fill: C.bg });

    const P = sketch.parts, K = sketch.links, n = P.length;
    const heads = {};
    for (const p of P) { const m = /^[A-Za-z0-9]+[_-](?=.)/.exec(p.name); if (m) heads[m[0]] = (heads[m[0]] || 0) + 1; }
    const prefix = Object.keys(heads).find(h => heads[h] >= Math.max(4, n * .6)) || '';
    const name = P.map(p => prefix && p.name.startsWith(prefix) ? p.name.slice(prefix.length) : p.name);
    const plain = K.map((l, k) => Object.assign({ k }, l)).filter(l => !l.nested);
    const joined = P.map(p => p.i).filter(i => plain.some(l => l.from === i || l.to === i));
    const alone = P.map(p => p.i).filter(i => !joined.includes(i));
    const down = plain.filter(l => !l.back), up = plain.filter(l => l.back);
    const users = i => new Set(P[i].usedBy.filter(k => !K[k].nested).map(k => K[k].from)).size;
    const most = Math.max(1, ...joined.map(users));
    const first = joined.filter(i => users(i) === most);

    // ---- which lines stand at rest, and which of those speak up ----
    const lead = new Set();
    for (const end of ['from', 'to']) {
      const best = new Map();
      for (const l of down) if (!best.has(l[end]) || best.get(l[end]).count < l.count) best.set(l[end], l);
      best.forEach(l => lead.add(l));
    }
    const dense = down.length > 60;
    const calm = down.length > joined.length * 1.4;
    for (const l of down.slice().sort((a, b) => b.count - a.count || a.k - b.k)) if (lead.size < joined.length * 1.3) lead.add(l);
    const showUp = up.length <= 8;
    const rest = down.filter(l => !dense || lead.has(l)).concat(showUp ? up : []);

    // ---- words at the head and foot ----
    const f = sketch.files;
    const said = !joined.length || first.length > 3 ? '' : `${list(first.map(i => name[i]), 3)} ${first.length > 1 ? 'are each' : 'is'} used by ${most} ${most > 1 ? 'parts' : 'part'}, more than any other.`;
    const headline = f.inCircles ? `${f.inCircles} of ${f.all} files are in a circle.` : 'No files are in a circle.';
    word(svg, 40, 50, sketch.name, 31);
    word(svg, 40, 79, `${said} ${headline}`.trim(), 17);
    word(svg, 40, 101, 'Each line points from a part to what it uses, mostly inward: the deeper in, the more is stacked above it.', 14, soft);
    const notes = [];
    if (down.length + (showUp ? up.length : 0) > rest.length) notes.push(`${down.length + (showUp ? up.length : 0) - rest.length} uses are not drawn; point at a part to see them.`);
    if (!showUp) notes.push(`${up.length} circular links point back outward and are not drawn; point at a part to see them.`);
    if (K.some(l => l.nested)) notes.push('Use between a folder and the parts inside it is not drawn.');
    if (prefix) notes.push(`Names are shown without “${prefix}”.`);
    notes.forEach((t, i) => word(svg, 40, H - 16 - (notes.length - 1 - i) * 16, t, 12.5, soft));

    // ---- rings ----
    const gBand = put(svg, 'g', {}), gLines = put(svg, 'g', {}), gHover = put(svg, 'g', {}), gBody = put(svg, 'g', {}), gText = put(svg, 'g', {});
    const S = Math.max(0, ...joined.map(i => P[i].step));
    const inStep = s => joined.filter(i => P[i].step === s);
    const pooled = new Set(sketch.circles.flat());
    const sub = i => P[i].circled && (!pooled.has(i)) ? `${P[i].circled} in a circle` : '';
    const size = joined.length > 30 ? 14 : 15.5;
    const biggest = Math.max(1, ...joined.map(users));
    const rad = i => (joined.length > 20 ? 6 : 8) + (S > 7 ? 9 : 13) * Math.sqrt(users(i) / biggest);
    const cx = W / 2, top = 116, foot = Math.max(8, notes.length * 16 - 26), cy = (top + H - foot) / 2;
    const RY = ((H - top - foot) / 2) * (1 - .55 / Math.max(3, Math.max(0, ...joined.map(i => P[i].step)) + 1)) - 6, SX = Math.min((W / 2 - 110) / RY, 1.55);
    // the innermost ring is wide enough for whoever stands on it
    const inner = inStep(S);
    const room = inner.reduce((s, i) => s + Math.max(2 * rad(i), wide(name[i], size)) + 24, 0);
    const R0 = inner.length === 1 ? 0 : Math.min(RY * .62, Math.max(58, room / (2 * Math.PI * (1 + SX) / 2)));
    // a lone centre keeps its neighbours at arm's length
    const near = R0 || Math.min(78, RY / 3);
    const ringR = s => !S ? RY * .6 : R0 ? R0 + (RY - R0) * (S - s) / S : s === S ? 0 : near + (RY - near) * (S - 1 - s) / Math.max(1, S - 1);
    const at = (a, r) => [cx + r * SX * Math.cos(a), cy + r * Math.sin(a)];

    for (let s = 0; s <= S; s++) {
      const gap = !S ? 80 : ringR(s) ? (RY - near) / Math.max(1, R0 ? S : S - 1) : near, r = ringR(s) + gap / 2;
      put(gBand, 'ellipse', { cx, cy, rx: r * SX, ry: r, fill: C.band[s % 2], stroke: C.rim, 'stroke-width': 1 });
    }

    // ---- angles ----
    const NA = 72, ang = new Float64Array(n), X = new Float64Array(n), Y = new Float64Array(n);
    const set = (i, a) => { ang[i] = a; [X[i], Y[i]] = at(a, ringR(P[i].step)); };
    // a spread start that keeps kin together: walk down from what nothing uses
    const seen = new Set(), order = [];
    const walk = i => { if (seen.has(i)) return; seen.add(i); order.push(i); for (const l of down.filter(l => l.from === i).sort((a, b) => b.count - a.count || a.k - b.k)) walk(l.to); };
    joined.slice().sort((a, b) => P[a].step - P[b].step || a - b).forEach(walk);
    order.forEach((i, k) => set(i, -Math.PI / 2 + 2 * Math.PI * (k + .5) / order.length));
    const E = P.map((_, i) => { const r = rad(i), w = Math.max(r, wide(name[i], size) / 2, wide(sub(i), 12) / 2); return [w + 2, r + 2, r + 18 + (sub(i) ? 14 : 0)]; });
    const box = i => [X[i] - E[i][0], Y[i] - E[i][1], X[i] + E[i][0], Y[i] + E[i][2]];
    const over = (a, b, pad) => Math.max(0, Math.min(a[2], b[2]) - Math.max(a[0], b[0]) + pad) * Math.max(0, Math.min(a[3], b[3]) - Math.max(a[1], b[1]) + pad);
    // a use goes round, its angle and its distance changing together
    const chord = (i, j, t) => [X[i] + (X[j] - X[i]) * t, Y[i] + (Y[j] - Y[i]) * t];
    const along = (i, j, way, t) => {
      if (way === 2) return chord(i, j, t);
      const ri = ringR(P[i].step), rj = ringR(P[j].step);
      if (!ri || !rj) { const a = ri ? [X[i], Y[i]] : [cx, cy], b = rj ? [X[j], Y[j]] : [cx, cy]; return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; }
      const d = turn(ang[j] - ang[i]) + way * 2 * Math.PI;
      // far apart on the same side of the middle: go out around it, not across
      let r = ri + (rj - ri) * t;
      if (ri === rj) r += (RY - R0) / Math.max(2, S) * .5 * Math.sin(Math.PI * t);
      return at(ang[i] + d * t, r);
    };
    const pts = (i, j, way, m) => { const a = []; for (let k = 0; k <= m; k++) a.push(along(i, j, way, k / m)); return a; };
    const hits = (p, b) => p[0] > b[0] && p[0] < b[2] && p[1] > b[1] && p[1] < b[3];
    const crossing = (a, b, c, d) => {
      const o = (p, q, r) => (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
      return o(a, b, c) * o(a, b, d) < 0 && o(c, d, a) * o(c, d, b) < 0;
    };
    const weigh = l => .35 + Math.sqrt(l.count / Math.max(1, ...down.map(e => e.count)));
    const paths = new Map();
    const trace = l => paths.set(l, pts(l.from, l.to, !l.back && Math.abs(turn(ang[l.to] - ang[l.from])) < 1.9 ? 2 : 0, 10));
    rest.forEach(trace);
    const topBox = [cx - 34, cy - RY - 20, cx + 34, cy - ringR(S) - 26];
    const cost = i => {
      const bi = box(i);
      let s = 0;
      for (const j of joined) if (j !== i) {
        const o = over(bi, box(j), 8); if (o) s += 300 + o * .5;
        // spread round the whole sky
        s += Math.max(0, 330 - Math.hypot((X[i] - X[j]) / SX, Y[i] - Y[j])) * Math.min(.3, 4 / joined.length);
      }
      if (ringR(P[i].step)) s += over(bi, topBox, 4) * .3;
      for (const l of rest) {
        if (l.from === i || l.to === i) {
          const p = paths.get(l);
          s += Math.abs(turn(ang[l.to] - ang[l.from])) * 34 * weigh(l);
          for (const q of joined) if (q !== l.from && q !== l.to) { const b = box(q); if (p.some(x => hits(x, b))) s += 30; }
          for (const m of rest) if (m !== l && lead.has(m) && m.from !== l.from && m.to !== l.to && m.from !== l.to && m.to !== l.from) {
            const q = paths.get(m);
            for (let a = 0; a < 10; a += 2) for (let b = 0; b < 10; b += 2) if (crossing(p[a], p[a + 2], q[b], q[b + 2])) s += 11;
          }
        } else if (paths.get(l).some(x => hits(x, bi))) s += 30;
      }
      return s;
    };
    const turnTo = (i, a) => { set(i, a); for (const l of rest) if (l.from === i || l.to === i) trace(l); };
    const movable = joined.filter(i => ringR(P[i].step));
    for (let pass = 0; pass < 8 && movable.length > 1; pass++) {
      let moved = false;
      for (const i of movable) {
        let best = ang[i], least = cost(i);
        for (let k = 0; k < NA; k++) { turnTo(i, -Math.PI / 2 + 2 * Math.PI * (k + .5) / NA); const v = cost(i); if (v < least - 1) { least = v; best = ang[i]; moved = true; } }
        turnTo(i, best);
      }
      if (pass < 4) for (let a = 0; a < movable.length; a++) for (let b = a + 1; b < movable.length; b++) {
        const i = movable[a], j = movable[b];
        if (P[i].step !== P[j].step) continue;
        const before = cost(i) + cost(j), ai = ang[i], aj = ang[j];
        turnTo(i, aj); turnTo(j, ai);
        if (cost(i) + cost(j) >= before - 1) { turnTo(i, ai); turnTo(j, aj); } else moved = true;
      }
      if (!moved) break;
    }

    // ---- lines ----
    const wMax = Math.max(20, ...plain.map(l => l.count));
    const width = l => 1.8 + (dense ? 4 : 6) * Math.sqrt(l.count / wMax);
    const route = l => {
      let best, least = 1e9;
      const inside = Math.min(ringR(P[l.from].step), ringR(P[l.to].step));
      for (const way of l.back ? [0, 1, -1] : [2, 0]) {
        for (const bow of l.back ? [30, -30, 52, -52] : [0, 14, -14, 30, -30, 52, -52, 80, -80]) {
          const p = pts(l.from, l.to, way, 240);
          const a = p[0], b = p[240], len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
          p.forEach((q, k) => { const s = Math.sin(Math.PI * k / 240) * bow; q[0] -= (b[1] - a[1]) / len * s; q[1] += (b[0] - a[0]) / len * s; });
          let v = Math.abs(bow) * .02 + Math.abs(way % 2) * 2, run = 0;
          for (let k = 1; k <= 240; k++) run += Math.hypot(p[k][0] - p[k - 1][0], p[k][1] - p[k - 1][1]);
          v += (run - len) * .02 + run * .002;
          for (const q of joined) if (q !== l.from && q !== l.to) { const bx = box(q); for (let k = 12; k < 232; k += 8) if (hits(p[k], bx)) v += 1; }
          // a chord that cuts across the middle tangles with everything there
          if (way === 2) for (let k = 12; k < 232; k += 12) if (Math.hypot((p[k][0] - cx) / SX, p[k][1] - cy) < inside * .6) v += .06;
          for (let k = 12; k < 232; k += 6) if (hits(p[k], topBox)) v += .5;
          if (p.some(q => q[0] < 12 || q[0] > W - 12 || q[1] < top - 8 || q[1] > H - foot + 8)) v += 40;
          if (v < least) { least = v; best = p; }
        }
      }
      // from the rim of one dot to the rim of the other
      const far = (q, i) => Math.hypot(q[0] - X[i], q[1] - Y[i]);
      return best.filter(q => far(q, l.from) > rad(l.from) + 1 && far(q, l.to) > rad(l.to) + 3);
    };
    const path = p => 'M' + p.map(q => q[0].toFixed(1) + ' ' + q[1].toFixed(1)).join('L');
    const made = new Map();
    const line = (l, into, strong) => {
      const g = put(into, 'g', {});
      if (!made.has(l.k)) made.set(l.k, route(l));
      const p = made.get(l.k);
      if (p.length < 4) return g;
      const color = l.circular ? C.loop : C.line, w = width(l), head = Math.max(8.5, w * 1.9);
      let cut = p.length - 1, gone = 0;
      while (cut > 1 && gone < head * .8) { gone += Math.hypot(p[cut][0] - p[cut - 1][0], p[cut][1] - p[cut - 1][1]); cut--; }
      const body = p.slice(0, cut + 1), tip = p[p.length - 1], from = p[cut];
      const op = strong ? (dense ? .85 : .95) : .3;
      if (l.back) put(g, 'path', { d: path(body), fill: 'none', stroke: color, 'stroke-width': Math.min(3, w * .7), 'stroke-dasharray': '6 4' });
      else if (!strong) put(g, 'path', { d: path(body), fill: 'none', stroke: color, 'stroke-width': 1 });
      else {
        const L = [], R = [];
        body.forEach((q, i) => {
          const a = body[Math.max(0, i - 1)], b = body[Math.min(body.length - 1, i + 1)], len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
          const half = w * (1 - .6 * i / Math.max(1, body.length - 1)) / 2, nx = -(b[1] - a[1]) / len * half, ny = (b[0] - a[0]) / len * half;
          L.push([q[0] + nx, q[1] + ny]); R.push([q[0] - nx, q[1] - ny]);
        });
        put(g, 'path', { d: path(L.concat(R.reverse())) + 'Z', fill: color });
      }
      const a = Math.atan2(tip[1] - from[1], tip[0] - from[0]) * 180 / Math.PI, h = strong ? head : 7;
      put(g, 'path', { d: `M0 0L${-h} ${-h * .5}L${-h * .72} 0L${-h} ${h * .5}Z`, fill: color, transform: `translate(${tip[0].toFixed(1)} ${tip[1].toFixed(1)}) rotate(${a.toFixed(1)})` });
      g.style.opacity = op; g.dataset.op = op;
      return g;
    };
    const strongAt = l => l.back || !calm || lead.has(l);
    const marks = rest.slice().sort((a, b) => strongAt(a) - strongAt(b) || a.count - b.count).map(l => ({ l, g: line(l, gLines, strongAt(l)) }));

    // ---- which way is in, said on the rings themselves ----
    const taken = joined.map(box);
    const label = (t, x, y, s, o, into) => {
      const w = wide(t, s);
      taken.push([x - w / 2, y - s, x + w / 2, y + 3]);
      return word(into || gText, x, y, t, s, Object.assign({ 'text-anchor': 'middle' }, halo, o));
    };
    if (S && joined.length) {
      const y0 = cy - RY, y1 = cy - Math.max(ringR(S), 30) - 22;
      if (y1 - y0 > 60 && !joined.some(i => over(box(i), [cx - 22, y0 + 6, cx + 22, y1], 2))) {
        for (let y = y0 + 16; y < Math.min(y1 - 8, y0 + 60); y += 14) put(gText, 'path', { d: `M${cx - 7} ${y}l7 7l7 -7`, fill: 'none', stroke: C.soft, 'stroke-width': 1.6 });
        label('uses', cx, y0 + 9, 14, soft);
      }
    }

    // ---- parts ----
    const parts = [];
    const lowest = joined.filter(i => P[i].step === S);
    const body = (i, x, y, r, still) => {
      const p = P[i], g = put(gBody, 'g', { tabindex: 0, style: 'cursor:pointer;outline:none' });
      put(g, 'circle', { cx: x, cy: y, r, fill: !still && S && p.step === S ? C.core : C.dot, stroke: C.bg, 'stroke-width': 2 });
      if (p.circled) {
        // the share of its files that are in a circle, as an arc round it
        const e = r + 3.5, a = Math.min(.999, Math.max(.08, p.circled / p.files)) * 2 * Math.PI;
        const q = t => `${x + e * Math.sin(t)} ${y - e * Math.cos(t)}`;
        put(g, 'circle', { cx: x, cy: y, r: e, fill: 'none', stroke: C.loop, 'stroke-width': 1, opacity: .35 });
        put(g, 'path', { d: `M${q(0)}A${e} ${e} 0 ${a > Math.PI ? 1 : 0} 1 ${q(a)}`, fill: 'none', stroke: C.loop, 'stroke-width': 3 });
      }
      put(g, 'circle', { cx: x, cy: y, r: Math.max(13, r), fill: 'transparent' });
      const names = (ks, end) => list(ks.map(k => name[K[k][end]]), 12) || 'nothing';
      put(g, 'title', {}, `${p.name}: ${p.lines.toLocaleString('en')} lines in ${p.files} files${p.circled ? `, ${p.circled} of them in a circle` : ''}\nuses ${names(p.uses, 'to')}\nused by ${names(p.usedBy, 'from')}`);
      parts.push({ i, g });
      return g;
    };
    for (const i of joined) body(i, X[i], Y[i], rad(i));
    // names go below, or where there is most room
    for (const i of joined.slice().sort((a, b) => users(b) - users(a) || a - b)) {
      const r = rad(i) + (P[i].circled ? 4 : 0), w = Math.max(wide(name[i], size), wide(sub(i), 12)), two = sub(i) ? 14 : 0;
      const spots = [[0, r + 15, 'middle'], [r + 6, 5 - two / 2, 'start'], [-r - 6, 5 - two / 2, 'end'], [0, -r - 6 - two, 'middle']];
      let best, least = 1e9;
      spots.forEach(([dx, dy, anchor], k) => {
        const x = X[i] + dx, y = Y[i] + dy, x0 = anchor === 'middle' ? x - w / 2 : anchor === 'end' ? x - w : x;
        const b = [x0, y - 12, x0 + w, y + 4 + two];
        let v = k * 3 + (b[0] < 8 || b[2] > W - 8 || b[1] < top - 14 || b[3] > H - foot + 14 ? 500 : 0);
        joined.forEach((q, j) => { if (q !== i) v += over(b, [X[q] - rad(q), Y[q] - rad(q), X[q] + rad(q), Y[q] + rad(q)], 2); });
        for (const t of taken.slice(joined.length)) v += over(b, t, 3);
        for (const m of marks) if (strongAt(m.l)) for (const q of made.get(m.l.k)) if (hits(q, b)) v += 2.5;
        if (v < least) { least = v; best = [x, y, anchor, b]; }
      });
      taken.push(best[3]);
      const g = parts.find(p => p.i === i).g;
      word(g, best[0], best[1], name[i], size, Object.assign({ 'text-anchor': best[2] }, halo));
      if (sub(i)) word(g, best[0], best[1] + 14, sub(i), 12, Object.assign({ 'text-anchor': best[2], 'font-style': 'italic' }, halo, { fill: C.loop }));
    }
    // circles that show between parts, said once each
    const clear = (t, spots, s, o) => {
      const w = wide(t, s);
      const open = ([x, y]) => x - w / 2 > 8 && x + w / 2 < W - 8 && y - s > top - 12 && y < H - 14 && !taken.some(q => over([x - w / 2, y - s, x + w / 2, y + 3], q, 2));
      const crossed = ([x, y]) => [...made.values()].reduce((v, p) => v + p.filter(q => hits(q, [x - w / 2 - 3, y - s - 2, x + w / 2 + 3, y + 5])).length, 0);
      const at_ = spots.filter(open).map(q => [crossed(q), q]).sort((a, b) => a[0] - b[0]).map(q => q[1])[0];
      if (at_) label(t, at_[0], at_[1], s, o);
      return !!at_;
    };
    const loose = [];
    for (const c of sketch.circles) {
      const all = c.length === joined.length && c.length > 3;
      const t = all ? `All ${c.length} linked parts are in one circle: each uses the others, directly or through others`
        : `In a circle: ${list(c.map(i => name[i]), 8)}`;
      loose.push(t);
    }
    loose.forEach((t, k) => word(gText, W - 40, H - 16 - (loose.length - 1 - k) * 17, t, 13.5, { 'text-anchor': 'end', fill: C.loop, 'font-style': 'italic' }));
    if (showUp && up.some(l => l.circular)) {
      const l = up.filter(l => l.circular).sort((a, b) => b.count - a.count)[0], p = made.get(l.k);
      clear('circular link', [.5, .4, .6, .3, .7].flatMap(t => { const q = p[Math.floor((p.length - 1) * t)]; return [[q[0] + 45, q[1] + 4], [q[0] - 45, q[1] + 4], [q[0], q[1] - 8], [q[0], q[1] + 18], [q[0] + 55, q[1] + 22], [q[0] - 55, q[1] + 22], [q[0], q[1] + 34], [q[0], q[1] - 26]]; }), 13, { fill: C.loop, 'font-style': 'italic' });
    }
    // parts nothing joins stand outside the rings
    if (alone.length) {
      const x = W - 40, y = top + 4;
      word(gText, x, y, 'No use to or from another part', 12.5, Object.assign({ 'text-anchor': 'end' }, soft));
      let ay = y + 24;
      alone.forEach(i => {
        const g = body(i, x - 8, ay, 6, true);
        word(g, x - 22, ay + 5, name[i], 14, Object.assign({ 'text-anchor': 'end' }, halo));
        if (sub(i)) word(g, x - 22, ay + 19, sub(i), 12, { 'text-anchor': 'end', fill: C.loop, 'font-style': 'italic' });
        ay += sub(i) ? 40 : 24;
      });
    }

    // ---- pointing ----
    const point = i => {
      gHover.replaceChildren();
      const mine = i < 0 ? [] : plain.filter(l => l.from === i || l.to === i);
      for (const l of mine) line(l, gHover, true);
      for (const m of marks) m.g.style.opacity = i < 0 ? m.g.dataset.op : .04;
      const near = new Set(mine.flatMap(l => [l.from, l.to]));
      for (const p of parts) p.g.style.opacity = i < 0 || p.i === i || near.has(p.i) ? '' : '.3';
    };
    for (const { i, g } of parts) {
      const on = () => { point(i); hover(i); }, out = () => { point(-1); hover(-1); };
      g.addEventListener('pointerenter', on); g.addEventListener('pointerleave', out);
      g.addEventListener('focus', on); g.addEventListener('blur', out);
      g.addEventListener('click', () => pick(i));
      g.addEventListener('keydown', e => { if (e.key === 'Enter') pick(i); });
    }
  }

  drawings.push({ id: 'orbits', name: 'Orbits', says: 'Lines point to what each part uses; what most is built on sits inside.', draw });
})();
