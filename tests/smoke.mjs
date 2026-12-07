import fs from 'node:fs';
import path from 'node:path';

const config = JSON.parse(fs.readFileSync(`${process.env.LOCALAPPDATA}\\yViewer\\settings-rust.json`, 'utf8'));
config.Port = config.port; config.Token = config.token;
const markup = fs.readFileSync(new URL('../viewer.html', import.meta.url), 'utf8');
const script = markup.split('<script>')[1]?.split('</script>')[0];
if (!script) throw new Error('Viewer script not found');
new Function(script);
const base = `http://127.0.0.1:${config.Port}`;
const authorized = await fetch(`${base}/?key=${config.Token}`);
const unauthorized = await fetch(base);
if (authorized.status !== 200 || unauthorized.status !== 401) throw new Error(`HTTP status ${authorized.status}/${unauthorized.status}`);
const cookie = authorized.headers.get('set-cookie')?.split(';')[0];
const resumed = await fetch(base, { headers: { Cookie: cookie ?? '' } });
if (!cookie || resumed.status !== 200 || authorized.headers.get('referrer-policy') !== 'no-referrer') throw new Error('Session cookie or response security headers failed');
const unauthorizedClipboard = await fetch(`${base}/clipboard`);
if (unauthorizedClipboard.status !== 401) throw new Error('Unauthorized clipboard access was accepted');
const displayResponse = await fetch(`${base}/displays?key=${config.Token}`);
const displays = await displayResponse.json();
if (displayResponse.status !== 200 || !displays.length || !displays[0].width) throw new Error('Display enumeration failed');
const fileName = `smoke-${crypto.randomUUID()}.txt`;
const body = `yViewer transfer ${fileName}`;
let savedName;
try {
  const rejectedUpload = await fetch(`${base}/files/upload?name=${fileName}`, { method: 'POST', body });
  if (rejectedUpload.status !== 401) throw new Error('Unauthorized upload was accepted');
  const upload = await fetch(`${base}/files/upload?key=${config.Token}&name=${fileName}`, { method: 'POST', body });
  if (upload.status !== 200) throw new Error(`Upload failed: ${upload.status}`);
  savedName = (await upload.json()).name;
  const listed = await (await fetch(`${base}/files?key=${config.Token}`)).json();
  if (!listed.some(file => file.name === savedName)) throw new Error('Uploaded file not listed');
  const downloaded = await fetch(`${base}/files/get?key=${config.Token}&name=${encodeURIComponent(savedName)}`);
  if (downloaded.status !== 200 || await downloaded.text() !== body) throw new Error('Downloaded file mismatch');
} finally {
  if (savedName) {
    const savedPath = path.join(process.env.LOCALAPPDATA, 'yViewer', 'Transfers', savedName);
    for (let attempt = 0; attempt < 20; attempt++) {
      try { fs.rmSync(savedPath, { force: true }); break; }
      catch (error) { if (error.code !== 'EPERM' || attempt === 19) throw error; await new Promise(resolve => setTimeout(resolve, 100)); }
    }
  }
}
const ws = new WebSocket(`ws://127.0.0.1:${config.Port}/stream?key=${config.Token}`);
const timeout = setTimeout(() => { console.error('Frame timeout'); process.exit(1); }, 10000);
ws.addEventListener('message', async event => {
  const bytes = new Uint8Array(await event.data.arrayBuffer());
  if (bytes[0] !== 0xff || bytes[1] !== 0xd8 || bytes.length < 1000) throw new Error('Invalid JPEG frame');
  clearTimeout(timeout);
  console.log(JSON.stringify({ http: authorized.status, rejected: unauthorized.status, displays: displays.length, transfer: 'ok', jpegBytes: bytes.length }));
  ws.close();
  process.exit(0);
}, { once: true });
ws.addEventListener('error', event => { console.error(event); process.exit(1); }, { once: true });
