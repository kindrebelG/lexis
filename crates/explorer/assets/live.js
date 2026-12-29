// The address remembers place, view and colour, so a new page opens where this one was.
const kept = 'lexis-side';
$('#side').scrollTop = Number(sessionStorage.getItem(kept)) || 0;
const again = () => { sessionStorage.setItem(kept, $('#side').scrollTop); location.reload(); };
const news = new EventSource('events?after=' + data.session.version);
news.addEventListener('changed', again);
news.addEventListener('error', () => { $('#meta').textContent = 'lexis stopped · waiting'; });
news.addEventListener('open', () => { $('#meta').textContent = 'live · ' + clock(session.steps[session.steps.length - 1].at); });
$('#session').addEventListener('click', e => { if (e.target.id === 'anew') fetch('session', { method: 'POST', headers: { 'X-Lexis': '1' } }); });
