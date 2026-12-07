import fs from 'node:fs';
const config = JSON.parse(fs.readFileSync(`${process.env.LOCALAPPDATA}\\yViewer\\settings-rust.json`, 'utf8'));
const port = config.port, token = config.token;
const socket = new WebSocket(`ws://127.0.0.1:${port}/stream?key=${token}`);
const mode = Number(process.argv[2] ?? 1);
socket.addEventListener('open', () => socket.send(JSON.stringify({ type: 'quality', id: mode })));
let count = 0, bytes = 0, start = 0;
let finished = false;
const deadline = setTimeout(() => { console.error('Frame stream timed out'); process.exit(1); }, 12000);
socket.addEventListener('message', async event => {
  if (!start) start = performance.now();
  count++;
  bytes += event.data.size;
  if (performance.now() - start >= 5000) {
    finished = true; clearTimeout(deadline);
    console.log(JSON.stringify({ mode, fps: (count / ((performance.now() - start) / 1000)).toFixed(1), meanFrameKB: (bytes / count / 1024).toFixed(1), megabitsPerSecond: (bytes * 8 / (performance.now() - start) / 1000).toFixed(1) }));
    socket.close();
  }
});
socket.addEventListener('close', () => { if (!finished) { console.error('Frame stream closed early'); process.exit(1); } });
