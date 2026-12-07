import fs from 'node:fs';
const config = JSON.parse(fs.readFileSync(`${process.env.LOCALAPPDATA}\\yViewer\\settings-rust.json`, 'utf8'));
config.Port = config.port; config.Token = config.token;
const base = `http://127.0.0.1:${config.Port}`;
const authorized = await fetch(`${base}/?key=${config.Token}`);
const html = await authorized.text();
const script = html.split('<script>')[1]?.split('</script>')[0];
if (authorized.status !== 200 || !html.includes('yViewer · Wake Relay') || !script) throw new Error('Relay page failed');
new Function(script);
for (const endpoint of ['/stream', '/audio', '/displays', '/files', '/clipboard']) {
  const response = await fetch(`${base}${endpoint}?key=${config.Token}`);
  if (response.status !== 404) throw new Error(`${endpoint} exposed in relay mode`);
}
const info = await fetch(`${base}/wake-info?key=${config.Token}`);
if (info.status !== 200) throw new Error('Wake info unavailable');
const denied = await fetch(`${base}/wake`, { method: 'POST' });
if (denied.status !== 401) throw new Error('Unauthorized wake accepted');
console.log(JSON.stringify({ relay: 'ok', screenAndFiles: 'disabled', unauthorizedWake: denied.status }));
