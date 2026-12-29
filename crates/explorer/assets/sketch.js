// What the engine found, as the drawings get it: parts, links between them, and
// circles. A drawing sees nothing else, so no two can say different things.
function sketchOf(data) {
  const nodes = data.nodes || [], r = { parts: [], uses: [], circles: [], ...data.rings };
  const holds = nodes.map(() => -1);
  r.parts.forEach((p, k) => { if (p.at !== null) holds[p.at] = k; });
  nodes.forEach((n, i) => { if (holds[i] < 0 && i) holds[i] = holds[n.parent]; });
  const parts = r.parts.map((p, i) => ({ i, name: p.label, path: p.name, lines: p.lines, files: p.files, step: p.step, circle: p.circle, circled: p.circled, outside: !!p.outside?.length, inner: [], uses: [], usedBy: [] }));
  nodes.forEach((n, i) => { if (n.kind === 'file' && holds[i] >= 0) parts[holds[i]].inner.push({ name: n.name, lines: n.lines }); });
  parts.forEach(p => p.inner.sort((a, b) => b.lines - a.lines));
  const links = r.uses.map(([from, to, count, back, at, what, nested, circular]) => ({ from, to, count, back, nested, circular, example: { at, what } }));
  links.forEach((l, k) => { parts[l.from].uses.push(k); parts[l.to].usedBy.push(k); });
  const round = new Map();
  parts.forEach(p => { if (Number.isInteger(p.circle)) round.set(p.circle, [...(round.get(p.circle) || []), p.i]); });
  return {
    name: data.name, parts, links, circles: [...round.values()].sort((a, b) => b.length - a.length),
    files: { all: nodes.filter(n => n.kind === 'file').length, inCircles: r.circles.reduce((s, c) => s + c.length, 0), largestCircle: r.circles[0]?.length || 0 },
  };
}

// Each file of drawings/ adds itself here.
const drawings = [];

// Draws one into a box, `scale` times its own 1400 x 1000. Each has a tree of
// its own: the names it gives arrowheads and styles must not reach another.
function sheet(drawing, sketch, box, scale, on) {
  const host = document.createElement('div'), root = document.createElement('div');
  host.className = 'sheet';
  host.style.cssText = `width:1400px;height:1000px;transform-origin:0 0;transform:scale(${scale})`;
  root.style.cssText = 'position:relative;width:1400px;height:1000px;overflow:hidden';
  host.attachShadow({ mode: 'open' }).append(root);
  box.replaceChildren(host);
  try { drawing.draw(root, sketch, { W: 1400, H: 1000, pick() {}, hover() {}, ...on }); }
  catch (e) { console.error(drawing.id, e); root.textContent = 'This view could not draw the project.'; }
  return host;
}
