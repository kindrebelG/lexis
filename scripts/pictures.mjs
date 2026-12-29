// Takes the README's pictures again: node scripts/pictures.mjs [LEXIS]. Needs Chrome, on a Mac.
import { spawn, execFileSync } from 'node:child_process';
import { mkdtempSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
const root = path.join(import.meta.dirname, '..'), out = path.join(root, 'docs/images'), tmp = mkdtempSync(path.join(tmpdir(), 'pictures-'));
const sleep = ms => new Promise(r => setTimeout(r, ms));
const map = path.join(tmp, 'map.html');
mkdirSync(out, { recursive: true });
execFileSync(path.resolve(process.argv[2] || path.join(root, 'target/release/lexis')), ['model', root, '--html', map, '--history'], { stdio: 'ignore' });
const chrome = spawn('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', '--remote-debugging-port=0', '--user-data-dir=' + path.join(tmp, 'profile'), '--no-first-run', '--hide-scrollbars', '--force-color-profile=srgb', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
const address = await new Promise((ok, no) => { let s = ''; chrome.stderr.on('data', d => { s += d; const m = s.match(/ws:\/\/\S+/); if (m) ok(m[0]); }); setTimeout(() => no(new Error('Chrome did not start: ' + s)), 20000); });
const ws = new WebSocket(address), wait = new Map();
await new Promise(r => ws.addEventListener('open', r));
ws.addEventListener('message', e => { const m = JSON.parse(e.data), w = wait.get(m.id); if (w) { wait.delete(m.id); m.error ? w[1](new Error(m.error.message)) : w[0](m.result); } });
let id = 0;
const send = (method, params = {}, sessionId) => new Promise((ok, no) => { wait.set(++id, [ok, no]); ws.send(JSON.stringify({ id, method, params, sessionId })); });
for (const mode of ['dark', 'light']) for (const view of ['honeycomb', 'boxes', 'tree', 'time', 'building', 'metro', 'spine']) {
  const { targetId } = await send('Target.createTarget', { url: 'about:blank', newWindow: true });
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
  const s = (m, p) => send(m, p, sessionId);
  await s('Page.enable');
  await s('Emulation.setDeviceMetricsOverride', { width: 1440, height: 860, deviceScaleFactor: 1.5, mobile: false });
  await s('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: mode }] });
  await s('Page.navigate', { url: `file://${map}#view=${view}` });
  await s('Page.bringToFront');
  await sleep(2500);
  // The map alone, without the bar above it and the panel beside it.
  const { result } = await s('Runtime.evaluate', { returnByValue: true, expression: `(({x,y,width,height})=>({x,y,width,height}))(document.querySelector('#stage').getBoundingClientRect())` });
  const { data } = await s('Page.captureScreenshot', { format: 'png', clip: { ...result.value, scale: 1 } });
  writeFileSync(path.join(out, `${view}-${mode}.png`), Buffer.from(data, 'base64'));
  await send('Target.closeTarget', { targetId });
}
await send('Browser.close').catch(() => {});
process.exit(0);
