// The watershed. Each part is a lake; a river runs from a part down into what it
// uses, narrow where it leaves and wide where it arrives. Height is the engine's
// step. Parts of one circle stand in one shared pool. Every fact is from `sketch`;
// only places and courses are worked out here.
(() => {
  const NS = SVG;
  const SERIF = "'Iowan Old Style','Palatino',Georgia,serif";
  const list = (a, m) => a.length > m ? `${a.slice(0, m).join(', ')} and ${a.length - m} more` : a.length < 2 ? a.join('') : `${a.slice(0, -1).join(', ')} and ${a[a.length - 1]}`;

  function draw(root, sketch, { W, H, dark, pick, hover }) {
    const C = dark
      ? { bg: '#101214', ink: '#e8e6e1', soft: '#969da3', water: '#5b93ad', lake: '#1d3f4f', shore: '#7fb6cd', loop: '#b3a0ea', pool: '#201c2c', poolEdge: '#584a75' }
      : { bg: '#fbfaf7', ink: '#22272b', soft: '#6b6e69', water: '#5e8fa6', lake: '#d3e4e6', shore: '#3f7189', loop: '#6f52b5', pool: '#f0ebf6', poolEdge: '#c4b5da' };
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
    const wide = (t, size) => { ruler.font = `italic ${size}px ${SERIF}`; return ruler.measureText(t).width; };
    const halo = { stroke: C.bg, 'stroke-width': 4, 'paint-order': 'stroke', 'stroke-linejoin': 'round' };
    const word = (into, x, y, t, size, o) => put(into, 'text', Object.assign({ x, y, 'font-family': SERIF, 'font-size': size, fill: C.ink }, o), t);
    put(svg, 'rect', { width: W, height: H, fill: C.bg });

    const P = sketch.parts, K = sketch.links, n = P.length;
    // A prefix most names carry says nothing.
    const heads = {};
    for (const p of P) { const m = /^[A-Za-z0-9]+[_-](?=.)/.exec(p.name); if (m) heads[m[0]] = (heads[m[0]] || 0) + 1; }
    const prefix = Object.keys(heads).find(h => heads[h] >= Math.max(4, n * .6)) || '';
    const name = P.map(p => prefix && p.name.startsWith(prefix) ? p.name.slice(prefix.length) : p.name);

    const got = P.map(p => p.usedBy.reduce((s, k) => s + (K[k].nested ? 0 : K[k].count), 0));
    const joined = P.map(p => p.i).filter(i => P[i].uses.concat(P[i].usedBy).some(k => !K[k].nested));
    const alone = P.map(p => p.i).filter(i => !joined.includes(i));
    const plain = K.map((l, k) => Object.assign({ k }, l)).filter(l => !l.nested);
    const down = plain.filter(l => !l.back), up = plain.filter(l => l.back);
    const showUp = up.length <= 8;

    // ---- which rivers are drawn at rest ----
    const cap = down.length > 70 ? Math.max(24, Math.round(joined.length * 1.6)) : Math.max(30, Math.round(joined.length * 1.8));
    const drawn = new Set();
    if (down.length <= cap) down.forEach(l => drawn.add(l));
    else {
      for (const end of ['from', 'to']) {
        const best = new Map();
        for (const l of down) if (!best.has(l[end]) || best.get(l[end]).count < l.count) best.set(l[end], l);
        best.forEach(l => drawn.add(l));
      }
      for (const l of down.slice().sort((a, b) => b.count - a.count || a.k - b.k)) if (drawn.size < cap) drawn.add(l);
    }
    if (showUp) up.forEach(l => drawn.add(l));

    // ---- title ----
    const users = i => new Set(P[i].usedBy.filter(k => !K[k].nested).map(k => K[k].from)).size;
    const top = Math.max(0, ...joined.map(users)), first = joined.filter(i => users(i) === top);
    const f = sketch.files;
    const headline = f.inCircles ? `${f.inCircles} of ${f.all} files are in a circle.` : 'No files are in a circle.';
    const said = !top ? 'No part here uses another.' : first.length > 3 ? '' : `${list(first.map(i => name[i]), 3)} ${first.length > 1 ? 'are each' : 'is'} used by ${top} ${top > 1 ? 'parts' : 'part'}, more than any other.`;
    word(svg, 44, 52, sketch.name, 31);
    word(svg, 44, 81, `${said} ${headline}`.trim(), 18);
    word(svg, 44, 104, 'Each river runs down from a part into what it uses. Wider means more use.', 14, { fill: C.soft, 'font-style': 'italic' });

    // ---- foot notes ----
    const notes = [];
    const hiddenDown = down.filter(l => !drawn.has(l)).length;
    if (hiddenDown) notes.push(`${hiddenDown} narrower rivers are not drawn; point at a part to see them.`);
    if (!showUp) notes.push(`${up.length} circular links run back up the hill and are not drawn; point at a part to see them.`);
    if (K.some(l => l.nested)) notes.push('Use between a folder and the parts inside it is not drawn.');
    if (prefix) notes.push(`Names are shown without “${prefix}”.`);

    // ---- places ----
    const many = joined.length;
    const S = Math.max(0, ...joined.map(i => P[i].step));
        const size = many > 32 ? 14 : 16;
    const most = Math.max(1, ...got);
    const rad = i => 7 + (S > 7 ? 17 : many > 20 ? 22 : 30) * Math.sqrt(got[i] / most);
    // files in a circle are said part by part, unless a shared pool already says so
    const pooled = new Set(sketch.circles.flat());
    const sub = i => P[i].circled && !pooled.has(i) ? `${P[i].circled} ${P[i].circled > 1 ? 'files' : 'file'} in a circle` : '';
    // box of a part about its lake centre: [left, right, up, down]; names stand beside, clear of the water
    const ext = i => {
      const r = rad(i), tw = Math.max(wide(name[i], size), wide(sub(i), 12.5));
      return [r * 1.1 + 4, r * 1.1 + 10 + tw, Math.max(r * .84, 11) + 2, Math.max(r * .84 + 2, sub(i) ? 24 : 12)];
    };
    const E = P.map((_, i) => ext(i));
    const footY = H - 22 - Math.max(0, notes.length - 1) * 17;
    const aloneRows = alone.length ? 1 + Math.floor(alone.reduce((s, i) => s + E[i][0] + E[i][1] + 20, 0) / (W - 260)) : 0;
    const crowded = joined.some(i => joined.filter(j => P[j].step === P[i].step).length > 9 && P[i].step === S);
    const yTop = 168, yBot = footY - (crowded ? 92 : 62) - aloneRows * 58;
    const x0 = 56, x1 = W - 56;
    const rows = new Map();
    for (const i of joined) { if (!rows.has(P[i].step)) rows.set(P[i].step, []); rows.get(P[i].step).push(i); }
    const X = new Float64Array(n), Y = new Float64Array(n);
    const gapY = S ? (yBot - yTop) / S : 0;
    for (const [s, r] of rows) {
      const need = r.reduce((a, i) => a + E[i][0] + E[i][1] + 14, 0);
      const tiers = need > (x1 - x0) * .72 ? (need > (x1 - x0) * 1.5 ? 3 : 2) : 1;
      r.forEach((i, k) => {
        Y[i] = (S ? yTop + gapY * s : (yTop + yBot) / 2) + (tiers > 1 ? (k % tiers - (tiers - 1) / 2) * Math.min(64, gapY * .34) : 0);
        X[i] = x0 + (x1 - x0) * (k + .5) / r.length;
      });
    }
    // Order rows by what they join, then give every part the best of many columns.
    for (let t = 0; t < 12; t++) for (const [, r] of rows) {
      const want = new Map(r.map(i => {
        let s = X[i] * .2, w = .2;
        for (const l of drawn) if (l.from === i || l.to === i) { s += X[l.from === i ? l.to : l.from]; w++; }
        return [i, s / w];
      }));
      const slots = r.map(i => X[i]).sort((a, b) => a - b);
      r.slice().sort((a, b) => want.get(a) - want.get(b) || a - b).forEach((i, k) => { X[i] = slots[k]; });
    }
    const rest = [...drawn];
    const box = i => [X[i] - E[i][0], Y[i] - E[i][2], X[i] + E[i][1], Y[i] + E[i][3]];
    const over = (a, b, pad) => Math.max(0, Math.min(a[2], b[2]) - Math.max(a[0], b[0]) + pad) * Math.max(0, Math.min(a[3], b[3]) - Math.max(a[1], b[1]) + pad);
    const through = (a, b, bx) => {
      const ax = X[a], ay = Y[a], cx = X[b], cy = Y[b];
      let c = 0;
      for (let t = .1; t < .95; t += .085) { const s = t * t * (3 - 2 * t), x = ax + (cx - ax) * s, y = ay + (cy - ay) * t; if (x > bx[0] && x < bx[2] && y > bx[1] && y < bx[3]) c++; }
      return c;
    };
    const cross = (a, b, c, d) => {
      if (a === c || a === d || b === c || b === d) return false;
      const o = (p, q, r) => (X[q] - X[p]) * (Y[r] - Y[p]) - (Y[q] - Y[p]) * (X[r] - X[p]);
      return o(a, b, c) * o(a, b, d) < 0 && o(c, d, a) * o(c, d, b) < 0;
    };
    const circleMates = P.map(p => sketch.circles.find(c => c.includes(p.i)) || null);
    const cost = i => {
      const bi = box(i);
      let s = 0, near = 1e9;
      for (const j of joined) if (j !== i) {
        const o = over(bi, box(j), 12);
        if (o) s += 400 + o * .6;
        near = Math.min(near, Math.hypot(X[i] - X[j], (Y[i] - Y[j]) * 2));
      }
      for (const l of rest) {
        if (l.from === i || l.to === i) {
          const j = l.from === i ? l.to : l.from;
          s += Math.abs(X[i] - X[j]) * (.09 + .3 * l.count / most);
          for (const q of joined) if (q !== l.from && q !== l.to) s += 22 * through(l.from, l.to, box(q));
          for (const m of rest) if (cross(l.from, l.to, m.from, m.to)) s += 9;
        } else s += 22 * through(l.from, l.to, bi);
      }
      const mates = circleMates[i];
      if (mates && mates.length < joined.length) for (const j of mates) s += Math.abs(X[i] - X[j]) * .3 / mates.length;
      // nobody stands in the water of a circle they are not in
      for (const c of sketch.circles) {
        if (c.length >= joined.length) continue;
        const xs = c.map(j => X[j]), ys = c.map(j => Y[j]);
        const water = [Math.min(...xs) - 45, Math.min(...ys) - 20, Math.max(...xs) + 45, Math.max(...ys) + 20];
        for (const j of joined) if (!c.includes(j) && X[j] > water[0] && X[j] < water[2] && Y[j] > water[1] && Y[j] < water[3]) s += 260;
      }
      s -= Math.min(near, 260) * .45;
      s += Math.abs(X[i] - W / 2) * .025;
      return s;
    };
    for (let pass = 0; pass < 7; pass++) {
      let moved = false;
      for (const i of joined) {
        let best = X[i], least = cost(i);
        const lo = x0 + E[i][0], hi = x1 - E[i][1];
        for (let c = 0; c <= 48; c++) { X[i] = lo + (hi - lo) * c / 48; const v = cost(i); if (v < least - 1) { least = v; best = X[i]; moved = true; } }
        X[i] = best;
      }
      // trade places within a row
      for (const [, r] of rows) for (let a = 0; a < r.length; a++) for (let b = a + 1; b < r.length; b++) {
        const i = r[a], j = r[b], before = cost(i) + cost(j), xi = X[i], xj = X[j];
        X[i] = xj; X[j] = xi;
        if (cost(i) + cost(j) >= before - 1) { X[i] = xi; X[j] = xj; } else moved = true;
      }
      if (!moved) break;
    }
    if (joined.length) {
      const lo = Math.min(...joined.map(i => X[i] - E[i][0])), hi = Math.max(...joined.map(i => X[i] + E[i][1]));
      const k = Math.max(1, Math.min(1.6, (x1 - x0) / (hi - lo)));
      for (const i of joined) X[i] = W / 2 + (X[i] - (lo + hi) / 2) * k;
    }

    // ---- pools: one for each circle that shows between parts ----
    const gPool = put(svg, 'g', {}), gWater = put(svg, 'g', {}), gFaint = put(svg, 'g', {}), gLake = put(svg, 'g', {}), gWords = put(svg, 'g', {});
    const hull = pts => {
      pts.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
      const turn = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
      const half = seq => { const h = []; for (const p of seq) { while (h.length > 1 && turn(h[h.length - 2], h[h.length - 1], p) <= 0) h.pop(); h.push(p); } h.pop(); return h; };
      return half(pts).concat(half(pts.slice().reverse()));
    };
    const insidePoly = (p, poly) => { let c = false; for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) { const a = poly[i], b = poly[j]; if ((a[1] > p[1]) !== (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]) c = !c; } return c; };
    const poolWords = [];
    sketch.circles.forEach(c => {
      const pts = [];
      for (const i of c) { const b = box(i), m = 15; for (const [x, y] of [[b[0] - m, b[1] - m], [b[2] + m, b[1] - m], [b[0] - m, b[3] + m], [b[2] + m, b[3] + m]]) pts.push([x, y]); }
      const h = hull(pts);
      const clean = !joined.some(j => !c.includes(j) && insidePoly([X[j], Y[j]], h));
      const g = put(gPool, 'g', {});
      if (clean) {
        const mid = i => [(h[i][0] + h[(i + 1) % h.length][0]) / 2, (h[i][1] + h[(i + 1) % h.length][1]) / 2];
        let d = `M${mid(h.length - 1)}`;
        h.forEach((p, i) => { d += `Q${p} ${mid(i)}`; });
        put(g, 'path', { d: d + 'Z', fill: C.pool, stroke: C.poolEdge, 'stroke-width': 1.5 });
      } else {
        // others stand between: the pool is channels joining its members only
        const shape = (fill, grow) => {
          for (const i of c) put(g, 'ellipse', { cx: X[i], cy: Y[i], rx: rad(i) + 14 + grow, ry: rad(i) + 10 + grow, fill });
          for (const l of down) if (c.includes(l.from) && c.includes(l.to) && drawn.has(l)) put(g, 'path', { d: `M${X[l.from]} ${Y[l.from]}C${X[l.from]} ${(Y[l.from] + Y[l.to]) / 2} ${X[l.to]} ${(Y[l.from] + Y[l.to]) / 2} ${X[l.to]} ${Y[l.to]}`, fill: 'none', stroke: fill, 'stroke-width': 26 + grow * 2, 'stroke-linecap': 'round' });
        };
        shape(C.pool, 0);
      }
      const names = c.length === joined.length && joined.length > 3 ? `All ${c.length} linked parts use each other, directly or through others: one circle`
        : c.length > 3 ? `${c.length} parts in one circle` : `${list(c.map(i => name[i]), 3)}: a circle`;
      const topY = Math.min(...h.map(p => p[1])), xs = h.filter(p => p[1] < topY + 2).map(p => p[0]);
      const botY = Math.max(...h.map(p => p[1])), lx = Math.min(...h.map(p => p[0])), rx = Math.max(...h.map(p => p[0]));
      poolWords.push({ t: names, x: (Math.min(...xs) + Math.max(...xs)) / 2, y: topY - 7, topY, botY, lx, rx });
    });

    // ---- rivers ----
    const wMax = Math.max(20, ...plain.map(l => l.count));   // a single use is never a broad river
    const width = l => 1.6 + (down.length > 70 ? 10 : many > 20 ? 13 : 19) * Math.sqrt(l.count / wMax);
    const solid = joined.map(box);
    const bez = (a, c1, c2, b, t) => { const u = 1 - t; return [0, 1].map(k => u * u * u * a[k] + 3 * u * u * t * c1[k] + 3 * u * t * t * c2[k] + t * t * t * b[k]); };
    // where rivers leave and arrive: side by side, ordered by where they go
    const off = new Map();
    for (const i of joined) for (const end of ['from', 'to']) {
      const other = end === 'from' ? 'to' : 'from';
      const ls = plain.filter(l => l[end] === i && !l.back && drawn.has(l)).sort((a, b) => X[a[other]] - X[b[other]]);
      const sum = ls.reduce((s, l) => s + width(l) + 2, 0), span = Math.min(rad(i) * 1.5, sum);
      let acc = 0;
      for (const l of ls) { off.set(end + l.k, -span / 2 + span * (acc + width(l) / 2 + 1) / sum); acc += width(l) + 2; }
    }
    const course = l => {
      const i = l.from, j = l.to, d = Math.sign(Y[j] - Y[i]) || 1;
      let a, b, tries;
      if (l.back) {
        // back up the hill: leave and arrive by the side, clear of the river that answers it
        const s = X[j] >= X[i] ? 1 : -1;
        a = [X[i] - rad(i) * .9, Y[i]]; b = [X[j] - rad(j) * .9, Y[j]];
        const bow = 46 + Math.abs(Y[j] - Y[i]) * .1;
        tries = [-bow, bow, -bow * 2, bow * 2].map(o => {
          const q = [X[i] + (o < 0 ? -1 : 1) * rad(i) * .9, Y[i]], r = [X[j] + (o < 0 ? -rad(j) * .9 : rad(j) * .2), Y[j] + (o < 0 ? 0 : rad(j) * .8)];
          return [q, [q[0] + o, q[1] + (r[1] - q[1]) * .25], [r[0] + o, r[1] - (r[1] - q[1]) * .25], r, Math.abs(o) * .02 + (o * s > 0 ? .5 : 0)];
        });
      } else {
        a = [X[i] + (off.get('from' + l.k) || 0), Y[i] + d * rad(i) * .7];
        b = [X[j] + (off.get('to' + l.k) || 0), Y[j] - d * rad(j) * .82];
        const h = (b[1] - a[1]) * .5;
        tries = [0, -50, 50, -110, 110, -200, 200, -320, 320].map(o => [a, [a[0] + o, a[1] + h], [b[0] + o, b[1] - h], b, Math.abs(o) * .012]);
      }
      let best, least = 1e9;
      for (const c of tries) {
        let v = c[4];
        for (let t = .04; t < .98; t += .03) {
          const p = bez(c[0], c[1], c[2], c[3], t);
          joined.forEach((q, k) => { const s = solid[k]; if (q !== i && q !== j && p[0] > s[0] - 4 && p[0] < s[2] + 4 && p[1] > s[1] - 3 && p[1] < s[3] + 3) v += 1; });
          if (p[0] < 20 || p[0] > W - 20 || p[1] < 122 || p[1] > footY - 16) v += 2;
        }
        if (v < least) { least = v; best = c; }
      }
      const pts = [];
      for (let k = 0; k <= 70; k++) pts.push(bez(best[0], best[1], best[2], best[3], k / 70));
      return pts;
    };
    const path = pts => 'M' + pts.map(p => p[0].toFixed(1) + ' ' + p[1].toFixed(1)).join('L');
    const backFrom = (pts, far) => { let i = pts.length - 1, g = 0; while (i > 1 && g < far) { g += Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]); i--; } return i; };
    const arrow = (g, pts, color, s) => {
      const b = pts[pts.length - 1], a = pts[backFrom(pts, s * 1.5)];
      const ang = Math.atan2(b[1] - a[1], b[0] - a[0]) * 180 / Math.PI;
      put(g, 'path', { d: `M1 0L${-s * 1.7} ${-s}L${-s * 1.2} 0L${-s * 1.7} ${s}Z`, transform: `translate(${b[0].toFixed(1)} ${b[1].toFixed(1)}) rotate(${ang.toFixed(1)})`, fill: color });
    };
    const courses = new Map();
    const river = (l, into) => {
      const g = put(into, 'g', {});
      if (!courses.has(l.k)) courses.set(l.k, course(l));
      const pts = courses.get(l.k), w = width(l), color = l.circular ? C.loop : C.water;
      if (l.back) {
        const sw = Math.min(5, Math.max(1.8, w * .6));
        put(g, 'path', { d: path(pts), fill: 'none', stroke: C.bg, 'stroke-width': sw + 3 });
        put(g, 'path', { d: path(pts.slice(0, backFrom(pts, 8) + 1)), fill: 'none', stroke: color, 'stroke-width': sw, 'stroke-dasharray': '7 4' });
        arrow(g, pts, color, Math.max(6, sw * 1.3));
      } else {
        const head = Math.max(4.5, w * .68);
        const body = pts.slice(0, backFrom(pts, head * 1.2) + 1), L = [], R = [];
        body.forEach((p, i) => {
          const a = body[Math.max(0, i - 1)], b = body[Math.min(body.length - 1, i + 1)], len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
          const nx = -(b[1] - a[1]) / len, ny = (b[0] - a[0]) / len, half = w * (.36 + .64 * i / (body.length - 1)) / 2;
          L.push([p[0] + nx * half, p[1] + ny * half]); R.push([p[0] - nx * half, p[1] - ny * half]);
        });
        put(g, 'path', { d: path(L.concat(R.reverse())) + 'Z', fill: color, stroke: C.bg, 'stroke-width': 2.4, 'paint-order': 'stroke', 'stroke-linejoin': 'round' });
        arrow(g, pts, color, head);
      }
      return g;
    };
    const marks = [...drawn].sort((a, b) => a.back - b.back || b.count - a.count).map(l => ({ l, g: river(l, gWater) }));

    // ---- lakes ----
    const shore = (x, y, r, k) => {
      const pts = [];
      for (let i = 0; i < 60; i++) {
        const t = i / 60 * Math.PI * 2, q = 1 + .05 * Math.sin(3 * t + k * 2.3) + .035 * Math.sin(5 * t + k * 5.1);
        pts.push([x + Math.cos(t) * r * q * 1.08, y + Math.sin(t) * r * q * .84]);
      }
      return path(pts) + 'Z';
    };
    // still ponds: parts with no use to or from another
    if (alone.length) {
      const y = yBot + 78;
      word(gWords, 44, y - 30, 'No use to or from another part', 13, { fill: C.soft, 'font-style': 'italic' });
      let x = 56, row = 0;
      for (const i of alone) {
        const w = Math.max(18 + wide(name[i], size), 18 + wide(sub(i), 12.5));
        if (x + w > W - 40) { x = 56; row++; }
        X[i] = x; Y[i] = y + row * 42; x += w + 34;
      }
    }
    const parts = [];
    for (const i of joined.concat(alone)) {
      const p = P[i], r = alone.includes(i) ? 8 : rad(i), x = X[i], y = Y[i];
      const g = put(gLake, 'g', { tabindex: 0, style: 'cursor:pointer;outline:none' });
      put(g, 'path', { d: shore(x, y, r, i), fill: C.lake, stroke: C.shore, 'stroke-width': 1.5 });
      if (sub(i)) {
        // an eddy: the share of its files that are in a circle
        const e = Math.max(4.5, r * .5), a = Math.min(.999, Math.max(.3, p.circled / p.files)) * Math.PI * 2;
        const at = t => `${x + e * Math.cos(t - 1.6)} ${y + e * .84 * Math.sin(t - 1.6)}`;
        put(g, 'path', { d: `M${at(0)}A${e} ${e * .84} 0 ${a > Math.PI ? 1 : 0} 1 ${at(a)}`, fill: 'none', stroke: C.loop, 'stroke-width': 2.2, 'stroke-linecap': 'round' });
        const t = a - 1.6, hx = x + e * Math.cos(t), hy = y + e * .84 * Math.sin(t), h = Math.max(3.4, e * .34);
        put(g, 'path', { d: `M0 0L${-h} ${-h * .8}L${-h} ${h * .8}Z`, fill: C.loop, transform: `translate(${hx} ${hy}) rotate(${(t + Math.PI / 2) * 180 / Math.PI}) translate(${h * .6} 0)` });
      }
      const tx = x + r * 1.08 + 7, ty = sub(i) ? y : y + 5;
      word(g, tx, ty, name[i], size, Object.assign({ 'font-style': 'italic' }, halo));
      if (sub(i)) word(g, tx, ty + 15, sub(i), 12.5, Object.assign({ 'font-style': 'italic' }, halo, { fill: C.loop }));
      put(g, 'ellipse', { cx: x, cy: y, rx: Math.max(14, r), ry: Math.max(14, r), fill: 'transparent' });
      const names = (ks, end) => list(ks.map(k => name[K[k][end]]), 12) || 'nothing';
      put(g, 'title', {}, `${p.name}: ${p.lines.toLocaleString('en')} lines in ${p.files} files${p.circled ? `, ${p.circled} of them in a circle` : ''}\nuses ${names(p.uses, 'to')}\nused by ${names(p.usedBy, 'from')}`);
      parts.push({ i, g });
    }

    // words for pools and for circular links, where nothing else stands
    const taken = joined.map(box);
    // the first of the offered spots that is clear; failing that, the one least crossed by water
    const water = [...drawn].flatMap(l => courses.get(l.k));
    const place = (t, spots, s, o) => {
      const w = wide(t, s);
      let best, least = 1e9;
      spots.forEach(([x, y], k) => {
        x = Math.max(w / 2 + 12, Math.min(W - w / 2 - 12, x));
        const b = [x - w / 2, y - s, x + w / 2, y + 3];
        let v = k * .1 + (b[1] < 114 || b[3] > footY - 14 ? 1000 : 0);
        for (const q of taken) if (over(b, q, 2)) v += 100;
        for (const p of water) if (p[0] > b[0] - 3 && p[0] < b[2] + 3 && p[1] > b[1] - 2 && p[1] < b[3] + 2) v += 1;
        if (v < least) { least = v; best = [x, y, b]; }
      });
      taken.push(best[2]);
      word(gWords, best[0], best[1], t, s, Object.assign({ 'text-anchor': 'middle', 'font-style': 'italic' }, halo, o));
    };
    for (const p of poolWords) {
      const w = wide(p.t, 14) / 2, mid = (p.lx + p.rx) / 2, spots = [[p.x, p.y], [p.x, p.y - 18], [mid + w * .7, p.y], [mid - w * .7, p.y], [mid, p.botY + 17]];
      for (const t of [.1, .35, .6, .85]) { const y = p.topY + (p.botY - p.topY) * t; spots.push([p.rx + w + 8, y], [p.lx - w - 8, y]); }
      place(p.t, spots, 14, { fill: C.loop });
    }
    if (showUp && up.some(l => l.circular)) {
      const l = up.filter(l => l.circular).sort((a, b) => b.count - a.count)[0], pts = courses.get(l.k);
      const far = pts.reduce((m, p) => Math.abs(p[0] - (X[l.from] + X[l.to]) / 2) > Math.abs(m[0] - (X[l.from] + X[l.to]) / 2) ? p : m, pts[35]);
      const t = 'circular link', s = far[0] < (X[l.from] + X[l.to]) / 2 ? -1 : 1;
      const d = wide(t, 13) / 2 + 7;
      place(t, [35, 25, 45, 15, 55].flatMap(k => [[pts[k][0] + s * d, pts[k][1] + 4], [pts[k][0] - s * d, pts[k][1] + 4]]).concat([[far[0] + s * d, far[1] + 4]]), 13, { fill: C.loop });
    }
    notes.forEach((t, i) => word(svg, 44, footY + i * 17, t, 12.5, { fill: C.soft, 'font-style': 'italic' }));

    // ---- pointing ----
    const point = i => {
      gFaint.replaceChildren();
      const mine = i < 0 ? [] : plain.filter(l => l.from === i || l.to === i);
      for (const l of mine) if (!drawn.has(l)) river(l, gFaint);
      for (const m of marks) m.g.style.opacity = i < 0 || m.l.from === i || m.l.to === i ? '' : '.08';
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

  drawings.push({ id: 'river', name: 'River', says: 'Water runs down from each part into what it uses.', draw });
})();
