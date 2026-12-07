<div align="center">
  <img src="assets/logo.png" alt="yViewer logo" width="96" height="96">
  <h1>yViewer</h1>
  <p>A private, browser-based remote desktop host for Windows. Built in Rust.</p>
  <p><a href="README.tr.md">Türkçe</a> · <a href="#quick-start">Quick start</a> · <a href="#how-it-works">How it works</a> · <a href="#security-and-limitations">Security</a></p>
</div>

## What it does

yViewer runs on the Windows computer you want to control. Start sharing, copy its access link, then open that link in a browser on another device in your trusted network. The viewer needs no installation.

| Feature | Details |
| --- | --- |
| Desktop and input | Live display, mouse, keyboard, display selection, zoom and pan |
| Audio | Optional system output capture; starts only when enabled in the viewer |
| File transfer | Upload files up to 100 MB and download from the host's Transfers folder |
| Clipboard | Read or write text on demand |
| Wake on LAN | Send a magic packet through a separate always-on Windows relay |
| Languages | Turkish and English in the desktop host and browser pages |
| Access | Random 128-bit link key, rotation from the host, no account or cloud service |

## Quick start

1. Download `yViewer-Setup-windows-x64.exe` from Releases and run it on the Windows 10/11 computer you want to access. The installer creates a desktop shortcut and Start menu entry. The portable `yViewer.exe` is also available.
2. Follow the three-screen introduction on first launch. Choose **Start sharing**.
3. Copy the link and open it on another device in the same private network. Allow yViewer through Windows Firewall for **Private networks** if Windows prompts you.
4. Select the remote screen to send keyboard input. Use the toolbar for audio, files, clipboard, display, quality and zoom.

Stopping sharing or closing the host ends access. Rotate the key in **Settings** if a link was shared with the wrong person. The key is part of the URL, so treat the whole link as a secret.

Open yViewer from the **desktop shortcut** or the **Start menu**. To remove it, use Windows **Settings → Apps → Installed apps → yViewer → Uninstall**. User settings and received files are stored separately under `%LOCALAPPDATA%\yViewer`.

### Connecting across networks

Use a private network overlay such as Tailscale. Install it on both devices and join the same tailnet. With yViewer running on the host, Tailscale Serve can provide private HTTPS:

```powershell
tailscale serve --bg --https=443 http://127.0.0.1:7443
```

Append the `/?key=...` part of the link shown by yViewer to the resulting `https://...ts.net` address. See [Tailscale Serve](https://tailscale.com/docs/reference/tailscale-cli/serve) for setup and removal. Do not forward yViewer's local HTTP port directly to the public internet.

### Waking a sleeping or powered-off PC

The target PC cannot run yViewer while it is off. Use a **second Windows device that stays on** in the same LAN. Start yViewer there with `--relay`, enter the target MAC address and broadcast address under **Wake on LAN**, and start the relay. The relay link opens a wake-only page; it does not expose that device's screen, input, clipboard or files.

Wake on LAN must also be enabled in the target PC's firmware and network adapter. Sending a packet does not prove the PC actually started.

## How it works

```mermaid
flowchart LR
  B[Browser viewer] <-->|HTTP + WebSocket on private network| H[Rust host]
  H --> C[Windows display capture]
  H --> J[JPEG encoder]
  H --> I[Mouse and keyboard injection]
  H --> A[WASAPI system audio]
  H --> F[Transfers folder and clipboard]
  B -. optional wake request .-> R[Always-on relay]
  R -. Wake-on-LAN packet .-> P[Target PC]
```

The native app uses **egui/eframe**. **Axum** serves embedded HTML/CSS/JavaScript pages and WebSocket endpoints. The host captures Windows displays through Windows Graphics Capture, encodes changed frames as JPEG with `jpeg-encoder`, and sends the newest frame over a WebSocket. If GPU capture cannot start, the host falls back to GDI via `screenshots` and `libjpeg-turbo-rs`. The browser sends pointer and keyboard events in the other direction; **Enigo** applies them to Windows. Optional audio uses **WASAPI loopback**, converted to 32 kHz mono PCM16 and played through the browser's Web Audio API. Files and clipboard use separate authenticated HTTP endpoints. Settings are saved in `%LOCALAPPDATA%\yViewer\settings-rust.json`.

Capture is event driven when Windows Graphics Capture is available: a still desktop produces few frames, while changes trigger updates. The JPEG/WebSocket path is **not** H.264/WebRTC, so performance depends on display resolution, network bandwidth, CPU and the amount of motion. The viewer offers Fast, Balanced and Sharp quality modes. On the development machine, the GDI fallback measured roughly 20 FPS in Balanced mode over localhost; this is not a guarantee or a zero-latency claim.

## Build and test

Install the [Rust toolchain](https://rustup.rs/) and the Windows C++ build tools, then run:

```powershell
cargo build --release
```

For a portable ZIP and Windows installer, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run `scripts\package.ps1`. The installer definition is `installer.iss` and installs per user without administrator privileges.

The binary is `target\release\yviewer.exe`. For local endpoint checks, start it with `--headless` and run the Node.js scripts in `tests/`:

```powershell
node tests/smoke.mjs
node tests/audio.mjs
node tests/perf.mjs 1
```

Use `--relay --headless` with `tests/relay.mjs` to check the wake-only routes. `--autostart` starts sharing when the host opens. The desktop Settings screen can register yViewer to start after Windows sign-in.

## Security and limitations

- yViewer binds to loopback and detected private IPv4 interfaces. The access key is 128 random bits and is checked on each HTTP and WebSocket request. The browser stores it for the current tab session after removing it from the address bar.
- Direct LAN mode uses **HTTP without transport encryption**. Use a trusted LAN or a private HTTPS tunnel such as Tailscale Serve. Do not expose port 7443 to the public internet.
- The local settings file contains the access key in plain text. Anyone with access to that Windows account can read it.
- Windows lock screens, UAC secure desktops, Ctrl+Alt+Del and unattended access before sign-in are not supported.
- Audio captures the default output device as a whole. Wake on LAN requires compatible hardware and an always-on relay.
- Frame rate and input delay depend on the host, browser, network and selected quality; zero latency is physically impossible.

## Project layout

| Path | Purpose |
| --- | --- |
| `src/ui.rs` | Native UI and first-run introduction |
| `src/server.rs` | Authenticated HTTP and WebSocket server |
| `src/remote.rs` | Display capture and input handling |
| `src/audio.rs` | WASAPI system audio capture |
| `viewer.html`, `wake.html` | Embedded browser interfaces |
| `assets/` | Logo and Windows icon |
| `installer.iss` | Windows installer, shortcuts and uninstaller |
| `tests/` | Connection, audio, relay and performance checks |
