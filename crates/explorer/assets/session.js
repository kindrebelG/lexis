// What changed since this session began. Only `lexis live` knows of one.
const session = data.session || null;
const clock = at => new Date(at).toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit', hour12: false });
const touched = new Map((session ? session.files : []).map(f => [f.path, f]));
const inSession = new Float64Array(N);
if (session) {
  const place = i => chain(i).slice(1).map(j => nodes[j].name).join('/');
  for (const i of files) if (touched.has(place(i))) inSession[i] = 1;
  for (let i = N - 1; i >= 0; i--) if (nodes[i].kind === 'module') inSession[i] = kids[i].reduce((s, c) => Math.max(s, inSession[c]), 0);
  LENSES.session = { name: 'This session', says: 'Files changed since this session began.', tint: i => (isWhole(i) && inSession[i] ? ['session', nodes[i].kind === 'file' ? .7 : .22] : null) };
}

function renderSession() {
  const box = $('#session');
  box.hidden = !session;
  if (!session) return;
  // More is better for some, less for others; size and two-way pairs are neither.
  const good = { 'Each linked to': -1, 'Lines each needs': -1, 'Folders free of outside %': 1 };
  const [was, now] = [session.steps[0], session.steps[session.steps.length - 1]];
  const rows = now.facts.map(([name, n], q) => {
    const by = Math.round((n - was.facts[q][1]) * 10) / 10, side = Math.sign(by) * (good[name] || 0);
    return el('div', { class: 'fact' }, metric('now ' + name, name), el('b', null, n.toLocaleString('en')),
      el('em', { class: side > 0 ? 'better' : side < 0 ? 'worse' : '' }, by ? (by > 0 ? '+' : '−') + Math.abs(by).toLocaleString('en') : '·'));
  });
  const at = path => files.find(i => pathOf(i) === path);
  const file = f => {
    const i = at(f.path), says = f.state === 'changed' ? (f.lines ? (f.lines > 0 ? '+' : '−') + Math.abs(f.lines) : 'edited') : f.state;
    return i === undefined ? el('li', { class: 'none' }, f.path + ' · ' + says) : placeButton(i, says);
  };
  const told = (key, name, items, says, more) => (items.length ? fold(key, `${name} (${items.length})`, false,
    term(key + ' says', 'What this is', says, more ? [el('p', null, more)] : []), el('ul', { class: 'told' }, ...items.map(worseItem))) : '');
  box.replaceChildren(
    el('h2', null, term('since', `This session · ${plural(session.steps.length - 1, 'save')}`, `Since ${clock(was.at)}.`)),
    told('worse', 'New circles or I/O', session.worse_told, 'Compared with the start of this session.', 'A declared core reaching I/O is listed as "Core rule broken".'),
    told('better', 'Circles removed', session.better_told, 'Folder pairs that no longer use each other.'),
    !session.worse.length && session.files.length ? term('passes', 'lexis fitness passes', 'No new circle, first I/O or core breach.', [el('p', null, 'It compares folders with the session start.')]) : '',
    session.files.length ? fold('files', `${plural(session.files.length, 'file')} changed`, false, el('ul', null, ...session.files.slice(0, 12).map(file)),
      session.files.length > 12 ? el('p', { class: 'dim' }, `+${session.files.length - 12}`) : '')
      : term('quiet', 'No changes yet', 'Save a file and this updates.'),
    fold('numbers', 'Numbers', false, ...rows),
    el('button', { id: 'anew', class: 'more' }, 'New session'));
}
