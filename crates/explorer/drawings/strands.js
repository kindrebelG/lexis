// Strands: the parts stand on a ring, users towards the top and what they are
// built on towards the bottom (the engine's step). Every link is one strand. All
// strands into one part gather into one bundle that ends in an arrow on it.
(function () {
  const NS = SVG;

  function draw(root, sketch, { W, H, dark, pick, hover }) {
    root.textContent = '';
    const P = sketch.parts, L = sketch.links, N = P.length, F = sketch.files;
    const ink = dark
      ? { bg: '#101214', text: '#eef1f3', dim: '#98a3ab', arc: '#59646d', idle: '#353c43', ring: '#b3a0ea', plain: '#7f929e', lead: '#4a535b', top: ['#4db6c9', '#e0a84a', '#7fbf6a', '#6f9bf0'] }
      : { bg: '#fbfaf7', text: '#161b20', dim: '#5a666f', arc: '#8d99a2', idle: '#d9d6cf', ring: '#6f52b5', plain: '#7f8e98', lead: '#c3bfb6', top: ['#0f7f95', '#a86a00', '#3f8030', '#2b5fc4'] };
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
    const parts = n => n + (n === 1 ? ' part' : ' parts');

    const inCircle = P.map(p => p.circle !== null && p.circle !== undefined && p.circle >= 0);
    const users = P.map(p => p.usedBy.length);
    // the most relied on: by how many parts use it
    const relied = P.filter(p => users[p.i]).sort((a, b) => users[b.i] - users[a.i] || b.lines - a.lines || a.i - b.i);
    const hue = new Map();
    // (parts tied with the fifth get none: the colours must not pick between equals)
    const cut = relied.length > 4 ? users[relied[4].i] : 0;
    relied.slice(0, 4).forEach((p, k) => { if (users[p.i] > Math.max(1, cut)) hue.set(p.i, ink.top[k]); });

    // ---- names: a folder inside another part says so
    const label = P.map(p => {
      let best = null;
      for (const q of P) if (q !== p && q.path && p.path && p.path.startsWith(q.path + '/') && (!best || q.path.length > best.path.length)) best = q;
      return best ? best.name + ' / ' + p.name : p.name;
    });

    // ---- places on the ring
    const PANEL = 340;
    const cx = (W - PANEL) / 2, cy = H / 2 + 6;
    const R = Math.min((W - PANEL) / 2 - 190, H / 2 - 66);
    const TAU = Math.PI * 2;
    const linked = P.filter(p => p.uses.length + p.usedBy.length), loose = P.filter(p => !(p.uses.length + p.usedBy.length));
    const M = linked.length;
    const order = linked.slice().sort((a, b) => a.step - b.step || a.i - b.i);
    const weight = P.map(p => 2 + Math.sqrt(p.uses.length + p.usedBy.length) * 1.6);
    const total = linked.reduce((s, p) => s + weight[p.i], 0) || 1;
    // two flanks, both read from the top down
    const flank = [[], []];
    const sum = [0, 0];
    for (const p of order) { const s = sum[0] <= sum[1] ? 0 : 1; flank[s].push(p); sum[s] += weight[p.i]; }
    const gap = Math.min(.05, TAU * .14 / (M || 1));
    const unit = (TAU - gap * M) / total;
    const arc = new Array(N);
    flank.forEach((list, side) => {
      // each flank fills its own half
      const u = (Math.PI - gap * list.length) / (sum[side] || 1);
      let a = gap / 2;
      for (const p of list) {
        const w = weight[p.i] * Math.min(u, unit * 1.25);
        arc[p.i] = { side, a0: a, a1: a + w };
        a += w + gap;
      }
      const spare = Math.PI - (a - gap / 2);
      const each = spare / (list.length || 1);
      list.forEach((p, k) => { const c = arc[p.i]; c.a0 += each * k + each / 2; c.a1 += each * k + each / 2; });
      for (const p of list) {
        const c = arc[p.i];
        if (side) [c.a0, c.a1] = [TAU - c.a1, TAU - c.a0];
        c.a = (c.a0 + c.a1) / 2;
      }
    });
    const at = (a, r) => [cx + r * Math.sin(a), cy - r * Math.cos(a)];
    const f = v => v.toFixed(1);

    // ---- where each strand starts and where each bundle arrives
    const delta = (a, b) => Math.atan2(Math.sin(b - a), Math.cos(b - a));
    const inA = new Array(N), outA = new Array(L.length);
    for (const p of linked) {
      const c = arc[p.i], span = c.a1 - c.a0, hasIn = p.usedBy.length > 0, n = p.uses.length;
      // arrivals take one end of the arc, the strands going out share the rest
      inA[p.i] = c.a;
      if (hasIn && n) inA[p.i] = c.side ? c.a0 + span * .28 : c.a1 - span * .28;
      if (!n) continue;
      let lo = c.a0, hi = c.a1;
      if (hasIn) { if (c.side) lo = c.a0 + span * .56; else hi = c.a1 - span * .56; }
      const list = p.uses.slice().sort((x, y) => delta(c.a + Math.PI, arc[L[y].to].a) - delta(c.a + Math.PI, arc[L[x].to].a));
      list.forEach((k, j) => { outA[k] = lo + (hi - lo) * (j + .5) / n; });
    }

    // ---- strands
    const maxCount = Math.max(1, ...L.map(l => l.count));
    const rIn = R - 9;
    const many = Math.min(1, Math.sqrt(45 / Math.max(1, L.length)));
    const wide = l => (1 + 3.6 * Math.sqrt(l.count / Math.max(30, maxCount))) * Math.max(.6, many);
    const strandColour = l => l.circular ? ink.ring : hue.get(l.to) || ink.plain;
    const layer = el('g', { fill: 'none', 'stroke-linecap': 'round' }, svg);
    const strands = L.map((l, k) => ({ l, k })).sort((a, b) => (hue.has(a.l.to) - hue.has(b.l.to)) || a.l.count - b.l.count || a.k - b.k);
    const els = new Array(L.length);
    for (const { l, k } of strands) {
      const a = outA[k], b = inA[l.to];
      const s = at(a, rIn), t = at(b, rIn - 13);
      const far = Math.abs(delta(a, b)) / Math.PI;
      const c1 = at(a, rIn * (.88 - .68 * far)), c2 = at(b, rIn * (.8 - .52 * far));
      const d = `M${f(s[0])} ${f(s[1])}C${f(c1[0])} ${f(c1[1])} ${f(c2[0])} ${f(c2[1])} ${f(t[0])} ${f(t[1])}`;
      const g = el('g', {}, layer);
      const col = strandColour(l);
      const base = hue.has(l.to) ? .85 : l.circular ? Math.max(.34, .7 * many) : Math.max(.35, .7 * many);
      const path = el('path', { d, stroke: col, 'stroke-width': wide(l), 'stroke-opacity': base }, g);
      el('circle', { cx: s[0], cy: s[1], r: Math.max(1.7, wide(l) * .65), fill: col }, g);
      el('title', {}, path).textContent = `${label[l.from]} uses ${label[l.to]}, ${l.count} ${l.count === 1 ? 'time' : 'times'}${l.circular ? ' (circular link)' : ''}`;
      els[k] = g;
    }
    // arrows: one for each part that is used, larger the more parts use it
    const most = Math.max(1, ...users);
    const heads = new Array(N);
    for (const p of P) {
      if (!users[p.i]) continue;
      const b = inA[p.i];
      const size = 5 + 6 * Math.sqrt(users[p.i] / most);
      const tip = at(b, R - 6), l = at(b - size * .6 / R, R - 8 - size * 1.5), r = at(b + size * .6 / R, R - 8 - size * 1.5);
      const col = p.usedBy.every(k => L[k].circular) ? ink.ring : hue.get(p.i) || ink.plain;
      heads[p.i] = el('path', { d: `M${f(tip[0])} ${f(tip[1])}L${f(l[0])} ${f(l[1])}L${f(r[0])} ${f(r[1])}Z`, fill: col, stroke: ink.bg, 'stroke-width': 1 }, svg);
    }

    // ---- the parts
    const partEls = P.map(() => []);
    const arcPath = (a0, a1, r0, r1) => {
      const big = a1 - a0 > Math.PI ? 1 : 0;
      const p = at(a0, r1), q = at(a1, r1), r = at(a1, r0), s = at(a0, r0);
      return `M${f(p[0])} ${f(p[1])}A${r1} ${r1} 0 ${big} 1 ${f(q[0])} ${f(q[1])}L${f(r[0])} ${f(r[1])}A${r0} ${r0} 0 ${big} 0 ${f(s[0])} ${f(s[1])}Z`;
    };
    const info = el('g', {}, svg);
    const focus = i => {
      const near = new Set([i]);
      L.forEach((l, k) => {
        const mine = l.from === i || l.to === i;
        els[k].setAttribute('opacity', mine ? 1 : .05);
        if (mine) near.add(l.from).add(l.to);
      });
      heads.forEach((h, j) => h && h.setAttribute('opacity', near.has(j) ? 1 : .15));
      partEls.forEach((list, j) => list.forEach(e => e.setAttribute('opacity', near.has(j) ? 1 : .3)));
      tell(i);
    };
    const rest = () => {
      els.forEach(e => e.setAttribute('opacity', 1));
      heads.forEach(h => h && h.setAttribute('opacity', 1));
      partEls.forEach(list => list.forEach(e => e.setAttribute('opacity', 1)));
      tell(-1);
    };
    const live = (e, i, stop) => {
      e.addEventListener('mouseenter', () => { focus(i); hover(i); });
      e.addEventListener('mouseleave', () => { rest(); hover(-1); });
      e.addEventListener('click', () => pick(i));
      if (stop) {
        e.addEventListener('focus', () => { focus(i); hover(i); });
        e.addEventListener('blur', () => { rest(); hover(-1); });
        e.addEventListener('keydown', ev => { if (ev.key === 'Enter') pick(i); });
      }
      partEls[i].push(e);
    };
    for (const p of linked) {
      const c = arc[p.i];
      const col = hue.get(p.i) || ink.arc;
      const g = el('g', { style: 'cursor:pointer' }, svg);
      el('path', { d: arcPath(c.a0, c.a1, R - 4, R + 7), fill: col }, g);
      if (inCircle[p.i]) el('path', { d: arcPath(c.a0, c.a1, R + 9.5, R + 12.5), fill: ink.ring }, g);
      live(g, p.i);
    }

    // ---- names, level with their arcs, pushed apart where they crowd
    const LINE = 31;
    for (const side of [0, 1]) {
      const list = linked.filter(p => arc[p.i].side === side).map(p => ({ p, y: at(arc[p.i].a, R + 30)[1] }));
      list.sort((a, b) => a.y - b.y);
      const step = Math.min(LINE, (H - 90) / Math.max(1, list.length - 1));
      let y = 62;
      for (const it of list) { it.ly = Math.max(y, it.y); y = it.ly + step; }
      y = H - 24;
      for (let k = list.length - 1; k >= 0; k--) { list[k].ly = Math.min(y, list[k].ly); y = list[k].ly - step; }
      const dir = side ? -1 : 1;
      for (const { p, ly } of list) {
        const a = arc[p.i].a;
        const dy = Math.min(Math.abs(ly - cy), R + 18);
        const x = cx + dir * Math.max(Math.sqrt((R + 22) ** 2 - dy * dy) + 8, R * .2);
        const [x0, y0] = at(a, R + 15);
        const bend = at(a, R + 22);
        if (Math.abs(ly - at(a, R + 30)[1]) > 7) el('path', { d: `M${f(x0)} ${f(y0)}L${f(bend[0])} ${f(bend[1])}L${f(x - dir * 4)} ${f(ly)}`, stroke: ink.lead, fill: 'none', 'stroke-width': .9 }, svg);
        const g = el('g', { tabindex: 0, role: 'button', 'aria-label': label[p.i], style: 'cursor:pointer;outline:none' }, svg);
        const anchor = side ? 'end' : 'start';
        const col = hue.get(p.i);
        say(label[p.i], x, ly - 2, { 'text-anchor': anchor, 'font-size': 13.5, 'font-weight': 600, fill: col || ink.text }, g);
        const bits = [];
        if (users[p.i]) bits.push('used by ' + users[p.i]);
        if (p.uses.length) bits.push('uses ' + p.uses.length);
        say(bits.join(' · ') || 'no links', x, ly + 11, { 'text-anchor': anchor, 'font-size': 11, fill: ink.dim }, g);
        live(g, p.i, true);
      }
    }

    // ---- the panel: what one strand is, what is relied on most, circles
    const x = W - PANEL + 6, pw = PANEL - 30;
    say(sketch.name, 24, 30, { 'font-size': 19, 'font-weight': 600 });
    say(F.inCircles ? `${F.inCircles} of ${F.all} files are in a circle` : 'No file is in a circle', 24, 49, { fill: ink.dim, 'font-size': 13 });
    const head = (t, y) => say(t, x, y, { 'font-size': 13, 'font-weight': 600 });
    const wrap = (t, y, at_, up) => {
      let line = '';
      for (const word of t.split(' ')) {
        const next = line ? line + ' ' + word : word;
        if (line && textW(next, 12) > pw) { say(line, x, y, at_, up); y += 16; line = word; } else line = next;
      }
      if (line) { say(line, x, y, at_, up); y += 16; }
      return y;
    };
    let y = 36;
    if (L.length) {
      // a real strand from this project, as the example
      const k = strands[strands.length - 1].k, l = L[k];
      head('One strand is one part using another', y); y += 30;
      const col = strandColour(l);
      el('path', { d: `M${x + 4} ${y}C${x + 80} ${y + 22} ${x + 200} ${y - 22} ${x + pw - 26} ${y}`, stroke: col, 'stroke-width': 3, fill: 'none' }, svg);
      el('circle', { cx: x + 4, cy: y, r: 3.2, fill: col }, svg);
      el('path', { d: `M${x + pw - 14} ${y}l-14 -7v14Z`, fill: col }, svg);
      el('path', { d: `M${x + pw - 9} ${y - 12}v24`, stroke: col, 'stroke-width': 7 }, svg);
      y += 27;
      say(label[l.from], x, y, { 'font-weight': 600, 'font-size': 12.5 });
      say(label[l.to], x + pw - 6, y, { 'text-anchor': 'end', 'font-weight': 600, 'font-size': 12.5 });
      y += 15;
      say('dot: the part that uses', x, y, { fill: ink.dim, 'font-size': 11 });
      say('arrow: the part used', x + pw - 6, y, { 'text-anchor': 'end', fill: ink.dim, 'font-size': 11 });
      y += 20;
      y = wrap('Thicker means used more often. Parts near the top use others; parts near the bottom are built on.' + (L.some(q => !q.circular && hue.has(q.to)) ? ' A coloured bundle leads into one of the parts most relied on.' : ''), y, { fill: ink.dim });
    } else {
      y = wrap('No part uses another, so there are no strands.', y, { fill: ink.dim });
    }

    y += 26;
    const lower = y;
    if (relied.length) {
      head('Relied on most', y); y += 18;
      say('number of parts that use it', x, y, { fill: ink.dim, 'font-size': 11 }); y += 20;
      const shown = relied.slice(0, 8);
      const nameW = Math.min(150, Math.max(...shown.map(p => textW(label[p.i], 12.5, 600))) + 12);
      for (const p of shown) {
        const col = hue.get(p.i) || ink.arc;
        const g = el('g', { style: 'cursor:pointer' }, svg);
        el('rect', { x: x - 4, y: y - 14, width: pw, height: 20, fill: ink.bg }, g);
        let name = label[p.i];
        while (textW(name, 12.5, 600) > nameW - 6 && name.length > 4) name = '…' + name.slice(2);
        say(name, x, y, { 'font-size': 12.5, 'font-weight': 600, fill: hue.get(p.i) || ink.text }, g);
        const w = (pw - nameW - 34) * users[p.i] / users[relied[0].i];
        el('rect', { x: x + nameW, y: y - 9, width: w, height: 9, fill: col }, g);
        say(String(users[p.i]), x + nameW + w + 6, y, { fill: ink.dim }, g);
        live(g, p.i);
        y += 22;
      }
      if (relied.length > shown.length) { say(`${relied.length - shown.length} more ${relied.length - shown.length === 1 ? 'is' : 'are'} on the ring`, x, y, { fill: ink.dim, 'font-size': 11 }); y += 16; }
    }

    y += 24;
    if (inCircle.some(Boolean)) {
      head('Circular links', y); y += 20;
      el('path', { d: `M${x} ${y - 4}h30`, stroke: ink.ring, 'stroke-width': 3 }, svg);
      say('violet strand: circular link', x + 40, y, { fill: ink.dim }); y += 19;
      el('path', { d: `M${x} ${y - 6}h30`, stroke: ink.arc, 'stroke-width': 8 }, svg);
      el('path', { d: `M${x} ${y - 14}h30`, stroke: ink.ring, 'stroke-width': 3 }, svg);
      say('outer violet rim: part is in a circle', x + 40, y, { fill: ink.dim }); y += 20;
      for (const c of sketch.circles.slice(0, 3)) {
        const names = c.slice(0, 4).map(i => label[i]).join(', ') + (c.length > 4 ? ` and ${c.length - 4} more` : '');
        y = wrap(`${parts(c.length)} use each other: ${names}.`, y, {});
        y += 4;
      }
    } else if (F.inCircles) {
      y = wrap('No circle runs between parts. The circles of files are inside single parts.', y, { fill: ink.dim });
    }

    if (loose.length) {
      let yy = H - 16;
      const names = loose.slice(0, 6).map(p => label[p.i]).join(', ') + (loose.length > 6 ? ` and ${loose.length - 6} more` : '');
      say('Not on the ring, no links to other parts: ' + names, 24, yy, { fill: ink.dim });
    }

    // what a pointed-at part does, in words
    const card = el('g', {}, svg);
    function tell(i) {
      card.textContent = '';
      if (i < 0) return;
      const p = P[i];
      el('rect', { x: x - 10, y: lower - 24, width: PANEL - 8, height: H - lower + 16, fill: ink.bg }, card);
      let yy = lower;
      say(label[i], x, yy, { 'font-size': 15, 'font-weight': 600 }, card); yy += 18;
      say(`${p.files} ${p.files === 1 ? 'file' : 'files'}${p.circled ? `, ${p.circled} in a circle` : ''}`, x, yy, { fill: ink.dim }, card); yy += 24;
      const block = (title, ks, other) => {
        say(title, x, yy, { 'font-weight': 600 }, card); yy += 17;
        const list = ks.slice().sort((a, b) => L[b].count - L[a].count);
        const room = Math.max(1, Math.floor((H - yy - 40) / 16 / (title === 'Uses' ? 2 : 1)));
        for (const k of list.slice(0, room)) {
          say(label[L[k][other]] + (L[k].circular ? '  (circular link)' : ''), x, yy, { fill: L[k].circular ? ink.ring : ink.text }, card);
          say(L[k].count + '×', x + pw, yy, { 'text-anchor': 'end', fill: ink.dim }, card);
          yy += 16;
        }
        if (!list.length) { say('no other part', x, yy, { fill: ink.dim }, card); yy += 16; }
        if (list.length > room) { say(`and ${list.length - room} more`, x, yy, { fill: ink.dim }, card); yy += 16; }
        yy += 12;
      };
      block('Uses', p.uses, 'to');
      block('Used by', p.usedBy, 'from');
    }
  }

  drawings.push({ id: 'strands', name: 'Strands', says: 'Each strand is one part using another; the arrow is on the part used.', draw });
})();
