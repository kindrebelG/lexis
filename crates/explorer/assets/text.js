// Words in three layers: a few at rest, one sentence on hover or focus, the
// detail on click or tap. The demo's drawings use this too. All text goes in as
// text, never as markup.
function el(tag, attrs, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k === 'onclick') e.addEventListener('click', v);
    else e.setAttribute(k, v);
  }
  e.append(...children.filter(c => c !== null && c !== undefined && c !== '').map(c => (c instanceof Node ? c : String(c))));
  return e;
}

// What the person has opened, kept while the panel is drawn anew.
const unfolded = new Map();
const isUnfolded = (key, otherwise = false) => unfolded.get(key) ?? otherwise;
let hints = 0;

// A button and its one sentence: shown on hover and focus, and read out with it.
function hinted(button, says) {
  if (!says) return [button];
  const id = 'hint' + ++hints;
  button.setAttribute('aria-describedby', id);
  return [button, el('span', { class: 'hint', id, role: 'tooltip' }, says)];
}

// A term: its sentence on hover, its detail on click. The detail starts with
// the sentence, so touch loses nothing.
function term(key, label, says, detail = [], cls = '') {
  const open = isUnfolded(key), id = 'deep' + ++hints;
  const deep = el('div', { class: 'deep', id }, says ? el('p', {}, says) : null, ...detail);
  deep.hidden = !open;
  const button = el('button', { class: 'term ' + cls, 'data-key': key, 'aria-expanded': open, 'aria-controls': id, onclick: () => {
    unfolded.set(key, deep.hidden);
    button.setAttribute('aria-expanded', deep.hidden);
    deep.hidden = !deep.hidden;
    hideHint();
  } }, label);
  return el('div', { class: 'x' }, ...hinted(button, says), deep);
}

// A closed heading over a list.
function fold(key, label, open, ...inside) {
  const d = el('details', {}, el('summary', { 'data-key': key }, label), ...inside);
  d.open = isUnfolded(key, open);
  d.addEventListener('toggle', () => { if (d.open !== isUnfolded(key, open)) unfolded.set(key, d.open); });
  return d;
}

let shownHint = null;
function hideHint() { shownHint?.classList.remove('shown'); shownHint = null; }
function showHint(button) {
  const id = button?.getAttribute?.('aria-describedby'), tip = id && document.getElementById(id);
  if (!tip || button.getAttribute('aria-expanded') === 'true') return;
  hideHint();
  shownHint = tip;
  tip.classList.add('shown');
  const at = button.getBoundingClientRect(), wide = tip.offsetWidth, high = tip.offsetHeight;
  tip.style.left = Math.max(6, Math.min(at.left, innerWidth - wide - 6)) + 'px';
  tip.style.top = (at.bottom + high + 6 > innerHeight ? at.top - high - 5 : at.bottom + 5) + 'px';
}
const described = e => e.target.closest?.('[aria-describedby]');
document.addEventListener('pointerover', e => { if (e.pointerType === 'mouse' && described(e)) showHint(described(e)); });
document.addEventListener('pointerout', e => { if (e.pointerType === 'mouse' && described(e) && !described(e).contains(e.relatedTarget)) hideHint(); });
document.addEventListener('focusin', e => { if (e.target.matches?.(':focus-visible')) showHint(described(e)); });
document.addEventListener('focusout', hideHint);
document.addEventListener('scroll', hideHint, true);
// Escape first puts away the sentence or the detail at hand.
document.addEventListener('keydown', e => {
  if (e.key !== 'Escape') return;
  let at = e.target.closest?.('.x');
  while (at && at.querySelector(':scope>.term')?.getAttribute('aria-expanded') !== 'true') at = at.parentElement.closest('.x');
  if (at) {
    const button = at.querySelector(':scope>.term');
    button.click();
    button.focus();
  } else if (shownHint) hideHint();
  else return;
  e.stopPropagation();
  e.preventDefault();
}, true);

// ---- circular links: the same words and numbers wherever they are told ----
const roundParts = lean.parts.filter(p => Number.isInteger(p.circle));
const inCircles = circleOf.size, largestCircle = Math.max(0, ...(lean.circles || []).map(c => c.length)), allFiles = nodes.filter(n => n.kind === 'file').length;
// The shortest end of a part's path that no other part has.
const partShort = k => {
  const steps = lean.parts[k].name.split('/');
  for (let n = 1; n < steps.length; n++) {
    const end = steps.slice(-n).join('/');
    if (lean.parts.every((p, j) => j === k || (p.name !== end && !p.name.endsWith('/' + end)))) return end;
  }
  return lean.parts[k].name;
};
const nestedParts = (a, b) => lean.parts[a].name.startsWith(lean.parts[b].name + '/') || lean.parts[b].name.startsWith(lean.parts[a].name + '/');
// The shortest way from one part to another over links that are not circular.
function wayFrom(from, to) {
  const came = new Map([[from, null]]), todo = [from];
  while (todo.length && !came.has(to)) {
    const at = todo.shift();
    for (const u of lean.uses) if (u[0] === at && !u[3] && !nestedParts(u[0], u[1]) && !came.has(u[1])) { came.set(u[1], u); todo.push(u[1]); }
  }
  const way = [];
  for (let u = came.get(to); u; u = came.get(u[0])) way.unshift(u);
  return way;
}
const CIRCLE = 'These files use each other, directly or through others.';

// `go` shows a pair on a map, where there is one.
function circlePair(u, go) {
  const [from, to] = u, key = 'pair ' + lean.parts[from].name + ' ' + lean.parts[to].name;
  const line = (w, circular) => [
    el('p', { class: 'way' }, el('b', {}, `${partShort(w[0])} → ${partShort(w[1])}`), ` ${plural(w[2], 'link')}${circular ? ', circular' : ''}`),
    el('p', { class: 'code' }, `${w[4]} uses ${w[5]}`)];
  const box = term(key, `${partShort(from)} → ${partShort(to)} · ${u[2].toLocaleString('en')}`, '', [
    el('p', {}, el('b', {}, `${partShort(from)} and ${partShort(to)}`)),
    el('p', {}, 'They use each other, directly or through others. Neither can be changed or tested fully alone.'),
    ...line(u, true), ...wayFrom(to, from).flatMap(w => line(w)),
    el('p', {}, 'Not an error in itself. It is worth knowing about.'),
    el('p', {}, 'Languages often allow this, for example inside one Rust crate.'),
    fold('counted ' + key, 'How this is counted', false,
      el('p', {}, 'The number counts the lesser side of the circle.'),
      el('p', {}, 'A folder and its own subfolder are not counted.')),
  ], 'pair');
  if (go) box.firstChild.addEventListener('click', () => go(from, to));
  return box;
}

// Folders that use each other inside what is drawn as one part.
function innerCircles() {
  const inner = lean.inner || [];
  return inner.length ? [term('inner', el('span', {}, el('b', {}, inner.length), ` ${inner.length === 1 ? 'circle' : 'circles'} inside parts`), 'Folders side by side that use each other, drawn here as one part.', [
    el('ul', {}, ...inner.slice(0, 6).map(([within, folders]) => el('li', {}, `${within}: ${folders.join(', ')}`))),
    inner.length > 6 ? el('p', {}, `And ${inner.length - 6} more.`) : null,
  ], 'figure')] : [];
}
function circles(go) {
  const none = !inCircles && !roundParts.length;
  if (none) return [term('circles', 'No circles', 'No file uses one that leads back to it.', [], 'figure')];
  const files = inCircles ? term('circles', el('span', {}, el('b', {}, inCircles.toLocaleString('en')), ` of ${allFiles.toLocaleString('en')} files in circles`), CIRCLE, [
    el('p', {}, `The largest circle holds ${plural(largestCircle, 'file')}.`),
    el('p', {}, 'Common in good code too. Worth a look where a small, basic part uses a large one.'),
  ], 'figure') : null;
  if (!roundParts.length) return [files];
  const rest = back.slice(5);
  return [...(files ? [files] : []), term('rounds', el('span', {}, el('b', {}, roundParts.length), ` of ${lean.parts.length} parts in ${new Set(roundParts.map(p => p.circle)).size === 1 ? 'one circle' : 'circles'}`),
    'These parts use each other, directly or through others.', [
      el('p', {}, 'A part is a folder or a large file. Parts can form a circle even where no files do.'),
      ...back.slice(0, 5).map(u => circlePair(u, go)),
      rest.length ? fold('pairs', `The rest (${plural(rest.length, 'pair')})`, false, ...rest.map(u => circlePair(u, go))) : null,
    ], 'figure')];
}
