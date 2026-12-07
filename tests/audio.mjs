import fs from 'node:fs';

const config = JSON.parse(fs.readFileSync(`${process.env.LOCALAPPDATA}\\yViewer\\settings-rust.json`, 'utf8'));
config.Port = config.port; config.Token = config.token;
const base = `http://127.0.0.1:${config.Port}`;
const denied = await fetch(`${base}/audio`);
const upgradeRequired = await fetch(`${base}/audio?key=${config.Token}`);
if (denied.status !== 401 || upgradeRequired.status !== 400)
  throw new Error(`Audio access checks failed: ${denied.status}/${upgradeRequired.status}`);

const ws = new WebSocket(`ws://127.0.0.1:${config.Port}/audio?key=${config.Token}`);
const result = await Promise.race([
  new Promise((resolve, reject) => {
    ws.addEventListener('message', event => {
      if (typeof event.data !== 'string') return;
      const message = JSON.parse(event.data);
      if (message.type === 'error') reject(new Error(message.message));
      else if (message.type === 'format') resolve(message);
    });
    ws.addEventListener('error', reject, { once: true });
  }),
  new Promise((_, reject) => setTimeout(() => reject(new Error('Audio format timeout')), 10000))
]);
ws.close();
if (result.sampleRate !== 32000 || result.channels !== 1 || result.encoding !== 'pcm16')
  throw new Error(`Unexpected audio format: ${JSON.stringify(result)}`);
console.log(JSON.stringify({ audio: 'ready', unauthorized: denied.status, ...result }));
