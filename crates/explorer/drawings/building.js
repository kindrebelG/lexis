// Building: each part is a room that stands on what it uses. Parts that form a
// circular link share one hall, held up by one column each. Parts, circles and
// directions are the engine's; only places and routes are worked out here.
(() => {
  const NS = SVG;
  const SANS = '-apple-system, "Helvetica Neue", sans-serif', SERIF = '"Iowan Old Style", Palatino, Georgia, serif';

  function draw(root, sketch, { W, H, dark, pick, hover }) {
    const ink = dark ? '#d9d4c8' : '#2b2a27', paper = dark ? '#101214' : '#fbfaf7';
    const soft = dark ? '#9a968c' : '#6c695f', stone = dark ? '#22252a' : '#efebe1', deep = dark ? '#2d3037' : '#e3ddcf';
    const beam = dark ? '#9c988e' : '#6a665e', solid = dark ? '#8d897f' : ink;
    const calm = dark ? '#b3a0ea' : '#6f52b5', lit = dark ? '#8cc4ff' : '#1d5fa8';
    const ctx = document.createElement('canvas').getContext('2d');
    const measure = (s, f) => { ctx.font = f; return ctx.measureText(s).width; };
    const svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('width', W); svg.setAttribute('height', H); svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
    root.replaceChildren(svg);
    const put = (into, tag, attrs, text) => {
      const e = document.createElementNS(NS, tag);
      for (const k in attrs) e.setAttribute(k, attrs[k]);
      if (text !== undefined) e.textContent = text;
      into.append(e); return e;
    };
    const words = (into, x, y, s, size, o = {}) => put(into, 'text', { x, y, fill: o.fill || ink, 'font-family': o.serif ? SERIF : SANS, 'font-size': size, 'font-weight': o.weight || 400, 'font-style': o.italic ? 'italic' : 'normal', 'text-anchor': o.anchor || 'start' }, s);

    const parts = sketch.parts, links = sketch.links, n = parts.length;
    const times = {};
    for (const p of parts) times[p.name] = (times[p.name] || 0) + 1;
    const name = k => (times[parts[k].name] > 1 ? parts[k].path : parts[k].name);
    const inner = k => (parts[k].circled ? `${parts[k].circled} ${parts[k].circled === 1 ? 'file' : 'files'} in a circle` : '');
    const left = 56, right = W - 56, avail = right - left, mid = W / 2;

    // ---- blocks: a circle is one hall, every other connected part is one room
    const blocks = [], blockOf = new Int32Array(n).fill(-1);
    for (const c of sketch.circles) { blocks.push({ hall: true, k: c.slice() }); for (const k of c) blockOf[k] = blocks.length - 1; }
    const loners = [];
    parts.forEach((p, k) => {
      if (blockOf[k] >= 0) return;
      if (n > 1 && !p.uses.length && !p.usedBy.length) return void loners.push(k);
      blockOf[k] = blocks.length; blocks.push({ k: [k] });
    });
    // What holds what up: links that are neither inside a circle, nor turned, nor between a folder and its inside.
    const down = blocks.map(() => new Set()), turned = [];
    let nestedCount = 0, circularCount = 0;
    for (const l of links) {
      const a = blockOf[l.from], b = blockOf[l.to];
      if (l.circular) { circularCount++; continue; }
      if (l.nested) { nestedCount++; continue; }
      if (a === b) continue;
      if (l.back) turned.push(l); else down[a].add(b);
    }
    const floor = blocks.map(() => -1);
    const lay = b => { if (floor[b] >= 0) return floor[b]; floor[b] = 0; let f = 0; for (const c of down[b]) f = Math.max(f, lay(c) + 1); return (floor[b] = f); };
    blocks.forEach((_, b) => lay(b));

    // A pillar for every use that no chain of other uses already shows.
    const reach = blocks.map(() => null);
    const below = b => { if (reach[b]) return reach[b]; const s = new Set(); reach[b] = s; for (const c of down[b]) { s.add(c); for (const d of below(c)) s.add(d); } return s; };
    blocks.forEach((_, b) => below(b));
    const pillars = [];
    let shortcuts = 0;
    blocks.forEach((_, a) => { for (const b of down[a]) { if (![...down[a]].some(c => c !== b && reach[c].has(b))) pillars.push({ a, b }); else shortcuts++; } });

    // ---- widths, and the size of type that lets every floor fit
    let FS = 17, GAP = 24;
    const nameW = (k, s) => measure(name(k), `600 ${s}px ${SANS}`);
    const colName = () => Math.min(14, Math.max(11.5, FS - 3));
    const hallWant = bl => Math.max(...bl.k.map(k => Math.max(nameW(k, colName()), measure('used by 88 parts', '11px ' + SANS))));
    const minW = it => {
      if (it.dummy) return 8;
      const bl = blocks[it.b];
      if (bl.hall) {
        const t = hallWant(bl) + 16;
        return Math.min(avail, Math.max(250, bl.k.length * Math.max(48, FS >= 15 ? t : FS > 12.5 ? t * .75 : t * .52) + 30));
      }
      const k = bl.k[0];
      return Math.max(nameW(k, FS), inner(k) ? measure(inner(k), '11px ' + SANS) : 0) + (FS > 13 ? 28 : 12);
    };
    const floorsNow = () => Math.max(0, ...floor) + 1;
    const rowsOf = () => { const r = Array.from({ length: floorsNow() }, () => []); blocks.forEach((_, b) => r[floor[b]].push({ b })); return r; };
    const rowW = r => r.reduce((s, i) => s + minW(i) + GAP, -GAP);
    const need = () => Math.max(0, ...rowsOf().map(rowW));
    while (FS > 13 && need() > avail) { FS -= .5; GAP = Math.max(12, GAP - 2); }
    while (FS > 11.5 && need() > avail) { FS -= .5; GAP = Math.max(8, GAP - 1); }
    // A floor still too wide becomes two: rooms on one floor do not use each other.
    for (let turn = 0; turn < 12; turn++) {
      const rows = rowsOf(), f = rows.findIndex(r => rowW(r) > avail && r.filter(i => !blocks[i.b].hall).length > 1);
      if (f < 0) break;
      const move = rows[f].filter(i => !blocks[i.b].hall).filter((_, i) => i % 2);
      blocks.forEach((_, b) => { if (floor[b] > f) floor[b]++; });
      for (const i of move) floor[i.b] = f + 1;
    }
    const F = blocks.length ? floorsNow() : 0;

    // ---- items on floors, with a slim place on every floor a pillar passes
    const items = [], rows = Array.from({ length: F }, () => []);
    blocks.forEach((bl, b) => { items[b] = { b, f: floor[b], nbr: [], hall: !!bl.hall }; rows[floor[b]].push(items[b]); });
    let hidden = 0;
    const climbs = [];
    for (const l of turned) {
      const a = blockOf[l.from], b = blockOf[l.to];
      if (floor[a] > floor[b]) { if (!pillars.some(p => p.a === a && p.b === b)) climbs.push({ a, b }); } else hidden++;
    }
    const members = pillars.concat(climbs);
    for (const e of members) {
      const A = items[e.a], B = items[e.b], step = Math.sign(B.f - A.f);
      let prev = A;
      e.way = [A];
      for (let f = A.f + step; f !== B.f; f += step) {
        const d = { dummy: true, f, nbr: [] };
        rows[f].push(d); d.nbr.push(prev); prev.nbr.push(d); e.way.push(d); prev = d;
      }
      prev.nbr.push(B); B.nbr.push(prev); e.way.push(B);
    }
    const index = () => rows.forEach(r => r.forEach((it, i) => { it.pos = (i + .5) / r.length; }));
    index();
    const mean = it => (it.nbr.length ? it.nbr.reduce((s, o) => s + o.pos, 0) / it.nbr.length : it.pos);
    for (let turn = 0; turn < 16; turn++) for (const r of turn % 2 ? rows : rows.slice().reverse()) {
      const key = new Map(r.map(it => [it, mean(it)]));
      r.sort((p, q) => key.get(p) - key.get(q));
      r.forEach((it, i) => { it.pos = (i + .5) / r.length; });
    }
    const cost = f => {
      let c = 0;
      for (const g of [f - 1, f]) {
        if (g < 0 || g + 1 >= rows.length) continue;
        const es = [];
        for (const a of rows[g]) for (const b of a.nbr) if (b.f === g + 1) es.push([a.pos, b.pos]);
        for (let i = 0; i < es.length; i++) for (let j = i + 1; j < es.length; j++) if ((es[i][0] - es[j][0]) * (es[i][1] - es[j][1]) < 0) c += 1;
        for (const [p, q] of es) c += Math.abs(p - q) * .6;
      }
      rows[f].forEach(it => { if (it.dummy) c += (.5 - Math.abs(it.pos - .5)) * 4; });
      return c;
    };
    for (let turn = 0; turn < 3; turn++) for (let f = 0; f < F; f++) {
      const r = rows[f];
      if (r.length > 40) continue;
      for (const it of r.slice()) {
        let at = r.indexOf(it), best = cost(f);
        for (let to = 0; to < r.length; to++) {
          r.splice(r.indexOf(it), 1); r.splice(to, 0, it); index();
          const c = cost(f); if (c < best - 1e-6) { best = c; at = to; }
        }
        r.splice(r.indexOf(it), 1); r.splice(at, 0, it); index();
      }
    }

    // ---- across: each near what it holds and what holds it
    for (const i of items) i.w = minW(i);
    for (const r of rows) for (const i of r) if (i.dummy) i.w = 8;
    const widest = Math.max(1, ...rows.map(r => r.reduce((s, i) => s + i.w + GAP, -GAP)));
    const roomy = Math.max(1, Math.min(1.45, avail * .55 / widest));
    const whole = blocks.length === 1 && blocks[0].hall;
    for (const i of items) {
      if (i.hall) { if (whole) i.w = Math.min(avail, Math.max(720, blocks[i.b].k.length * 112, i.w)); else i.w = Math.min(i.w * roomy, Math.max(i.w, 520)); }
      else i.w = Math.max(i.w * roomy, 96 * Math.min(1, FS / 15));
    }
    for (const r of rows) { let x = mid - r.reduce((s, i) => s + i.w + GAP, -GAP) / 2; for (const i of r) { i.x = x + i.w / 2; x += i.w + GAP; } }
    const settle = (r, want) => {
      const off = []; let at = 0;
      r.forEach((i, k) => { at += k ? r[k - 1].w / 2 + GAP + i.w / 2 : 0; off[k] = at; });
      const pool = [];
      r.forEach((i, k) => {
        const [t, wt] = want(i);
        pool.push({ sum: (t - off[k]) * wt, wt, n: 1 });
        while (pool.length > 1 && pool[pool.length - 2].sum / pool[pool.length - 2].wt >= pool[pool.length - 1].sum / pool[pool.length - 1].wt) {
          const q = pool.pop(), p = pool[pool.length - 1]; p.sum += q.sum; p.wt += q.wt; p.n += q.n;
        }
      });
      let k = 0; const lo = left + r[0].w / 2, hi = right - r[r.length - 1].w / 2 - off[r.length - 1];
      for (const p of pool) for (let j = 0; j < p.n; j++, k++) r[k].x = Math.min(hi, Math.max(lo, p.sum / p.wt)) + off[k];
    };
    for (let turn = 0; turn < 80; turn++) for (const r of turn % 2 ? rows : rows.slice().reverse()) if (r.length) settle(r, i => {
      if (!i.nbr.length) return [mid, .02];
      const wt = i.nbr.reduce((s, o) => s + (o.dummy ? 3 : 1), 0);
      return [i.nbr.reduce((s, o) => s + o.x * (o.dummy ? 3 : 1), 0) / wt * .93 + mid * .07, i.dummy ? 3 : 1];
    });
    for (const r of rows) for (const i of r) { i.l = i.x - i.w / 2; i.r = i.x + i.w / 2; }
    // Stretching: what carries spreads under it, then what stands reaches its supports.
    const grow = (it, wl, wr, step) => {
      const r = rows[it.f], k = r.indexOf(it);
      let i = k - 1, pass = 0; while (i >= 0 && r[i].dummy) { pass += 14; i--; }
      const minL = (i >= 0 ? r[i].r + GAP : left) + pass;
      let j = k + 1, after = 0; while (j < r.length && r[j].dummy) { after += 14; j++; }
      const maxR = (j < r.length ? r[j].l - GAP : right) - after;
      if (wl < it.l) it.l = Math.max(Math.min(it.l, minL), wl, it.l - step);
      if (wr > it.r) it.r = Math.min(Math.max(it.r, maxR), wr, it.r + step);
      for (let m = k - 1, edge = it.l - 6; m > i; m--) { const d = r[m]; if (d.r > edge) { d.r = edge; d.l = edge - 8; } edge = d.l - 6; }
      for (let m = k + 1, edge = it.r + 6; m < j; m++) { const d = r[m]; if (d.l < edge) { d.l = edge; d.r = edge + 8; } edge = d.r + 6; }
    };
    const cx = i => (i.l + i.r) / 2;
    const stand = rows.flatMap(r => r.filter(i => !i.dummy));
    for (let turn = 0; turn < 150; turn++) for (const it of stand) {
      const above = members.filter(e => e.b === it.b).map(e => e.way[e.way.length - 2]).filter(o => !o.dummy && !o.hall);
      if (above.length) grow(it, Math.min(...above.map(cx)) - 24, Math.max(...above.map(cx)) + 24, 3);
    }
    for (let turn = 0; turn < 150; turn++) for (const it of stand) for (const e of members) {
      if (e.a !== it.b || it.hall) continue;
      const o = e.way[e.way.length - 1];
      if (o.hall) continue;
      const c = cx(o);
      if (c < it.l + 14) grow(it, c - 24, it.r, 3);
      if (c > it.r - 14) grow(it, it.l, c + 24, 3);
    }
    if (rows.length) {
      const lo = Math.min(...stand.map(i => i.l)), hi = Math.max(...stand.map(i => i.r)), off = mid - (lo + hi) / 2;
      for (const r of rows) for (const i of r) { i.l += off; i.r += off; }
    }

    // ---- the columns of each hall: most used first
    const col = new Map();
    for (const it of items) {
      if (!it.hall) continue;
      const bl = blocks[it.b], inHall = new Set(bl.k);
      const got = k => parts[k].usedBy.length;
      const seq = bl.k.slice().sort((a, b) => got(b) - got(a) || parts[b].lines - parts[a].lines || a - b);
      const step = (it.r - it.l - 30) / seq.length;
      seq.forEach((k, i) => col.set(k, { x: it.l + 15 + step * (i + .5), step, got: got(k), i }));
      bl.seq = seq;
      const wantName = hallWant(bl) + 8;
      bl.tiers = Math.min(4, Math.max(1, Math.ceil(wantName / step)));
    }

    // ---- where each pillar stands: one straight line wherever the floors leave it room
    const taken = [];
    for (const e of members.slice().sort((p, q) => p.way.length - q.way.length)) {
      const A = items[e.a], B = items[e.b];
      const pad = i => (i.hall ? 22 : Math.min(13, (i.r - i.l) / 4));
      let lo = Math.max(A.l + pad(A), B.l + pad(B)), hi = Math.min(A.r - pad(A), B.r - pad(B));
      const l0 = Math.max(A.l, B.l), r0 = Math.min(A.r, B.r);
      if (lo > hi && r0 - l0 >= 10) lo = hi = (l0 + r0) / 2;
      const f0 = Math.min(A.f, B.f), f1 = Math.max(A.f, B.f);
      const narrow = A.hall ? B : B.hall ? A : (A.r - A.l < B.r - B.l ? A : B);
      let aim = (cx(narrow) * 2 + (Math.max(lo, hi) + Math.min(lo, hi)) / 2) / 3;
      // Into a hall, stand over the column of the part that is used.
      const real = links.filter(l => blockOf[l.from] === e.a && blockOf[l.to] === e.b);
      if (B.hall && real.length) aim = col.get(real[0].to).x;
      else if (A.hall && real.length) aim = col.get(real[0].from).x;
      let best = null, bc = Infinity;
      for (let x = lo; x <= hi; x += 2) {
        if (e.way.some(d => d.dummy && rows[d.f].some(o => !o.dummy && x > o.l - 9 && x < o.r + 9))) continue;
        let c = Math.abs(x - aim);
        for (const t of taken) if (t.f0 < f1 && t.f1 > f0 || t.f0 === f1 && t.b === e.a || t.f1 === f0 && t.b === e.b) {
          const d = Math.abs(t.x - x), share = t.b === e.b && A.f === t.af;
          if (d < 18 && !share) c += (18 - d) * (t.f0 < f1 && t.f1 > f0 ? 40 : 3);
        }
        if (c < bc) { bc = c; best = x; }
      }
      if (best !== null) { e.xs = e.way.map(() => best); taken.push({ x: best, f0, f1, b: e.b, af: A.f }); }
      else {
        const near = (i, x) => Math.max(i.l + pad(i), Math.min(i.r - pad(i), x));
        const mids = e.way.filter(i => i.dummy).map(d => d.f);
        let sx = null, sc = Infinity;
        for (let x = left - 10; x <= right + 10; x += 3) {
          if (mids.some(f => rows[f].some(o => !o.dummy && x > o.l - 9 && x < o.r + 9))) continue;
          const ax = near(A, x), bx = near(B, x);
          let c = Math.abs(ax - x) + Math.abs(bx - x) + (Math.abs(ax - x) > 1) * 60 + (Math.abs(bx - x) > 1) * 60;
          for (const t of taken) if (t.f0 < f1 && t.f1 > f0) { const d = Math.abs(t.x - x); if (d < 16) c += (16 - d) * 30; }
          if (c < sc) { sc = c; sx = x; }
        }
        const through = sx === null ? e.way.filter(i => i.dummy).map(cx) : mids.map(() => sx);
        const ax = near(A, through.length ? through[0] : cx(B)), bx = near(B, through.length ? through[through.length - 1] : ax);
        e.xs = [ax, ...through, bx];
        e.xs.forEach(x => taken.push({ x, f0, f1, b: -1 }));
      }
    }

    // ---- sideways runs: each gets its own height in the gap under a floor
    const runs = Array.from({ length: F }, () => []);
    for (const e of members) for (let i = 1; i < e.way.length; i++) if (e.xs[i] !== e.xs[i - 1])
      runs[e.way[i - 1].f].push({ e, i, lo: Math.min(e.xs[i], e.xs[i - 1]), hi: Math.max(e.xs[i], e.xs[i - 1]) });
    let lanesMost = 0;
    const laneOf = new Map(), laneCount = runs.map(list => {
      const lanes = [];
      for (const r of list.slice().sort((a, b) => (b.hi - b.lo) - (a.hi - a.lo))) {
        let at = lanes.findIndex(l => l.every(o => o.e.b === r.e.b || r.lo > o.hi + 8 || r.hi < o.lo - 8));
        if (at < 0) at = lanes.push([]) - 1;
        lanes[at].push(r); laneOf.set(r.e.b + ':' + r.e.a + ':' + r.i, at);
      }
      lanesMost = Math.max(lanesMost, lanes.length);
      return lanes.length;
    });

    // ---- heights
    const top = 118, floorLine = H - (loners.length ? 108 : 78), room = floorLine - top - 24;
    const hallFloor = rows.map(r => r.some(i => i.hall));
    const nHall = hallFloor.filter(Boolean).length, plain = F - nHall;
    const tiers = Math.max(1, ...blocks.filter(b => b.hall).map(b => b.tiers));
    const minHall = 96 + 34 + tiers * 30;
    let boxH = 48, gapH = 40;
    if (plain) {
      const each = (room - nHall * (minHall + 30)) / plain;
      boxH = Math.max(28, Math.min(plain < 6 ? 68 : 54, each * .58));
      gapH = Math.max(12, Math.min(Math.max(plain < 6 ? 80 : 58, lanesMost * 15 + 12), each - boxH));
    }
    const hallH = nHall ? Math.max(minHall, Math.min(F === 1 ? 600 : 250, (room - plain * (boxH + gapH) - (nHall - 1) * gapH) / nHall)) : 0;
    const total = plain * boxH + nHall * hallH + Math.max(0, F - 1) * gapH;
    const G = floorLine - Math.max(0, (room - total) * .42);
    const yb = [], yt = [];
    { let y = G; for (let f = 0; f < F; f++) { const h = hallFloor[f] ? hallH : boxH; yb[f] = y; yt[f] = y - h; y -= h + gapH; } }
    const ceil = it => (it.hall ? yt[it.f] : yb[it.f] - boxH);

    // ---- heading
    words(svg, left, 52, sketch.name, 31, { serif: true });
    const f = sketch.files;
    const fact = f.inCircles ? `${f.inCircles} of ${f.all} files are in a circle.` : `No files are in a circle.`;
    words(svg, left, 82, `${links.length ? 'Each part stands on what it uses.' : 'No part here uses another.'} ${fact}`, 18, { serif: true });

    // ---- ground
    const defs = put(svg, 'defs', {});
    const pat = put(defs, 'pattern', { id: 'building-earth', width: 6, height: 6, patternUnits: 'userSpaceOnUse', patternTransform: 'rotate(45)' });
    put(pat, 'line', { x1: 0, y1: 0, x2: 0, y2: 6, stroke: soft, 'stroke-width': 1, 'stroke-opacity': .9 });
    if (stand.length) {
      const g0 = Math.max(20, Math.min(mid - 260, ...stand.map(i => i.l - 46))), g1 = Math.min(W - 20, Math.max(mid + 260, ...stand.map(i => i.r + 46)));
      put(svg, 'rect', { x: g0, y: G, width: g1 - g0, height: 14, fill: 'url(#building-earth)', opacity: .65 });
      put(svg, 'line', { x1: g0, x2: g1, y1: G, y2: G, stroke: ink, 'stroke-width': 2 });
    }
    const lines = put(svg, 'g', {}), rooms = put(svg, 'g', {});
    const partEls = parts.map(() => []), shown = [], subs = [];

    // ---- pillars
    const thick = plain > 6 ? 5.5 : 7;
    for (const e of members) {
      const way = e.way, xs = e.xs, A = items[e.a], B = items[e.b];
      const start = yb[A.f], end = ceil(B);
      const pts = [[xs[0], start]];
      for (let i = 1; i < way.length; i++) if (xs[i] !== xs[i - 1]) {
        const g_ = way[i - 1].f, y = yb[g_] + gapH * (.1 + .8 * (laneOf.get(e.b + ':' + e.a + ':' + i) + 1) / (laneCount[g_] + 1));
        pts.push([xs[i - 1], y], [xs[i], y]);
      }
      pts.push([xs[way.length - 1], end]);
      const real = links.filter(l => !l.circular && !l.nested && blockOf[l.from] === e.a && blockOf[l.to] === e.b);
      const d = 'M' + pts.map(p => p.join(',')).join('L');
      const g = put(lines, 'g', {});
      put(g, 'path', { d, fill: 'none', stroke: beam, 'stroke-width': thick, 'stroke-linejoin': 'round' });
      put(g, 'path', { d, fill: 'none', stroke: deep, 'stroke-width': thick - 2.4, 'stroke-linejoin': 'round' });
      const w = thick + 7;
      put(g, 'rect', { x: xs[0] - w / 2, y: start, width: w, height: 3.5, fill: beam });
      put(g, 'rect', { x: xs[way.length - 1] - w / 2, y: end - 3.5, width: w, height: 3.5, fill: beam });
      shown.push({ e: g, a: real.map(l => l.from), b: real.map(l => l.to) });
    }

    const tip = (g, k) => {
      const uses = parts[k].uses.map(j => name(links[j].to)), by = parts[k].usedBy.map(j => name(links[j].from));
      put(g, 'title', {}, `${name(k)}: ${parts[k].files} files, ${parts[k].lines} lines${inner(k) ? '\n' + inner(k) : ''}\nuses: ${uses.join(', ') || 'no other part'}\nused by: ${by.join(', ') || 'no other part'}`);
    };
    const live = (g, k) => {
      g.setAttribute('tabindex', 0); g.style.cursor = 'pointer';
      g.addEventListener('click', () => pick(k));
      g.addEventListener('keydown', ev => { if (ev.key === 'Enter') pick(k); });
      g.addEventListener('pointerenter', () => { point(k); hover(k); });
      g.addEventListener('pointerleave', () => { point(-1); hover(-1); });
      tip(g, k); partEls[k].push(g);
    };

    // ---- rooms
    blocks.forEach((bl, bi) => {
      const it = items[bi];
      if (bl.hall) return drawHall(it, bl);
      const k = bl.k[0], y = ceil(it), x = it.l, w = it.r - it.l, base = it.f === 0;
      const g = put(rooms, 'g', {});
      put(g, 'rect', { x, y, width: w, height: boxH, fill: base ? deep : stone, stroke: ink, 'stroke-width': base ? 1.8 : 1.2 });
      if (base) put(g, 'rect', { x: x - 5, y: y + boxH - 5, width: w + 10, height: 5, fill: solid });
      // A roof on what nothing here uses.
      if (!parts[k].usedBy.length) {
        const rise = Math.max(8, Math.min(22, gapH * .5, w * .16));
        put(g, 'path', { d: `M${x - 7},${y}L${x + w / 2},${y - rise}L${x + w + 7},${y}Z`, fill: dark ? '#77736a' : beam, stroke: ink, 'stroke-width': 1.2 });
      }
      const two = inner(k) && boxH >= 36;
      words(g, x + w / 2, two ? y + boxH / 2 - 2 : y + boxH / 2 + FS * .34 - (base ? 2 : 0), name(k), FS, { anchor: 'middle', weight: 600 });
      if (two) words(g, x + w / 2, y + boxH / 2 + 13, inner(k), 11, { anchor: 'middle', fill: calm });
      live(g, k);
    });

    function drawHall(it, bl) {
      const x = it.l, w = it.r - it.l, floorY = yb[it.f], y = yt[it.f], h = floorY - y;
      const inHall = new Set(bl.k);
      const g0 = put(rooms, 'g', {});
      const roofed = !links.some(l => inHall.has(l.to) && !inHall.has(l.from));
      const big = h > 330;
      const rise = roofed ? Math.min(big ? 84 : 24, h * .14) : 0;
      const bandH = big ? 76 : 48, bandY = y + rise;
      put(g0, 'rect', { x, y: bandY, width: w, height: floorY - bandY, fill: paper });
      if (roofed) put(g0, 'path', { d: `M${x - 10},${bandY}L${x + w / 2},${y}L${x + w + 10},${bandY}Z`, fill: deep, stroke: ink, 'stroke-width': 1.6 });
      put(g0, 'rect', { x, y: bandY, width: w, height: bandH, fill: stone, stroke: ink, 'stroke-width': 1.6 });
      put(g0, 'rect', { x: x + 6, y: bandY + bandH - 7, width: w - 12, height: 3, fill: calm });
      const count = bl.k.length === 2 ? 'these two use each other' : `these ${bl.k.length} use one another, directly or through others`;
      if (big) {
        words(g0, x + w / 2, bandY + 36, 'Circular link', 25, { serif: true, anchor: 'middle', fill: calm });
        words(g0, x + w / 2, bandY + 58, count, 14, { serif: true, italic: true, anchor: 'middle' });
      } else {
        words(g0, x + w / 2, bandY + 20, 'Circular link', 15, { serif: true, anchor: 'middle', fill: calm, weight: 600 });
        const long = measure(count, 'italic 12px ' + SERIF) < w - 16;
        words(g0, x + w / 2, bandY + 35, long ? count : bl.k.length === 2 ? 'they use each other' : `${bl.k.length} parts`, 12, { serif: true, italic: true, anchor: 'middle' });
      }
      const tierH = 31, labelH = 6 + bl.tiers * tierH + 4, baseY = floorY - labelH, colTop = bandY + bandH;
      const most = Math.max(1, ...bl.k.map(k => col.get(k).got));
      put(g0, 'rect', { x, y: floorY - 5, width: w, height: 5, fill: solid });
      const size = colName();
      bl.seq.forEach((k, i) => {
        const c = col.get(k), step = c.step, wide = 6 + Math.max(0, Math.min(step - 22, 46)) * Math.pow(c.got / most, 1.8);
        const g = put(rooms, 'g', {});
        put(g, 'rect', { x: c.x - step / 2, y: colTop, width: step, height: floorY - colTop, fill: 'transparent' });
        put(g, 'rect', { x: c.x - wide / 2, y: colTop + 7, width: wide, height: Math.max(8, baseY - colTop - 12), fill: deep, stroke: ink, 'stroke-width': 1.2 });
        for (let fl = 1; fl < Math.floor(wide / 9); fl++) { const fx = c.x - wide / 2 + wide * fl / Math.floor(wide / 9); put(g, 'line', { x1: fx, x2: fx, y1: colTop + 12, y2: baseY - 10, stroke: soft, 'stroke-width': .7 }); }
        for (const [yy, extra, hh] of [[colTop, 12, 3], [colTop + 3, 6, 4], [baseY - 5, 6, 4], [baseY - 1, 12, 3]]) put(g, 'rect', { x: c.x - wide / 2 - extra / 2, y: yy, width: wide + extra, height: hh, fill: solid });
        const tier = i % bl.tiers, ty = baseY + 17 + tier * tierH;
        if (tier) put(g, 'line', { x1: c.x, x2: c.x, y1: baseY + 3, y2: ty - 12, stroke: soft, 'stroke-width': .8 });
        words(g, c.x, ty, name(k), size, { anchor: 'middle', weight: 600 });
        const long = bl.tiers * step > measure('used by 88 parts', '11px ' + SANS) + 4;
        const text = long ? (i === 0 ? `used by ${c.got} part${c.got === 1 ? '' : 's'}` : `used by ${c.got}`) : `${c.got}`;
        subs[k] = { el: words(g, c.x, ty + 12, text, 11, { anchor: 'middle', fill: soft }), text };
        live(g, k);
      });
    }

    // Parts that neither use nor are used: apart, below the ground.
    const notes = [];
    if (loners.length) {
      const lead = 'Uses no other part and is used by none:';
      const lw = measure(lead, 'italic 13px ' + SERIF) + 12;
      const wide = loners.map(k => measure(name(k), '12px ' + SANS) + 18);
      const lines_ = [[]]; let at = lw;
      loners.forEach((k, i) => { if (at + wide[i] > avail) { lines_.push([]); at = lw; } lines_[lines_.length - 1].push(i); at += wide[i] + 8; });
      lines_.slice(0, 2).forEach((line, row) => {
        const span = line.reduce((s, i) => s + wide[i] + 8, lw);
        let x = mid - span / 2 + lw;
        const y = G + 24 + row * 27;
        if (!row) words(svg, x - 10, y + 16, lead, 13, { serif: true, italic: true, anchor: 'end', fill: soft });
        for (const i of line) {
          const k = loners[i], g = put(rooms, 'g', {});
          put(g, 'rect', { x, y, width: wide[i], height: 23, fill: 'transparent', stroke: soft, 'stroke-dasharray': '3 3' });
          words(g, x + wide[i] / 2, y + 16, name(k), 12, { anchor: 'middle' });
          live(g, k); x += wide[i] + 8;
        }
      });
      const more = lines_.slice(2).flat().length;
      if (more) notes.push(`${more} more parts that use nothing and are used by nothing are not shown.`);
    }

    // ---- what is left out, in small type
    if (circularCount) notes.push('Uses inside a circular link have no pillar each: point at a part to see its own.');
    if (shortcuts) notes.push('A use that a longer way down already shows has no pillar.');
    if (nestedCount) notes.push(`${nestedCount} uses between a folder and something inside it are not drawn.`);
    if (hidden) notes.push(`${hidden} other uses are not drawn.`);
    const out = [''];
    for (const s of notes) {
      const t = out[out.length - 1] ? out[out.length - 1] + ' ' + s : s;
      if (measure(t, '11px ' + SANS) <= avail) out[out.length - 1] = t; else out.push(s);
    }
    if (out[0]) out.forEach((t, i) => words(svg, left, H - 10 - 14 * (out.length - 1 - i), t, 11, { fill: soft }));

    // ---- pointing: what it uses and what uses it
    function point(k) {
      const uses = new Set(), by = new Set();
      if (k >= 0) for (const l of links) { if (l.from === k) uses.add(l.to); if (l.to === k) by.add(l.from); }
      partEls.forEach((els, j) => els.forEach(g => g.setAttribute('opacity', k < 0 || j === k || uses.has(j) || by.has(j) ? 1 : .22)));
      for (const s of shown) s.e.style.opacity = k < 0 || s.a.includes(k) || s.b.includes(k) ? '' : .1;
      partEls.forEach((els, j) => {
        const word = k < 0 ? '' : j === k ? 'this one' : uses.has(j) && by.has(j) ? 'both ways' : uses.has(j) ? 'used by it' : by.has(j) ? 'uses it' : '';
        if (subs[j]) { subs[j].el.textContent = k < 0 ? subs[j].text : word; subs[j].el.style.fill = word ? lit : soft; }
      });
    }
  }

  drawings.push({ id: 'building', name: 'Building', says: 'Each part stands on what it uses; a hall holds a circular link.', draw });
})();
