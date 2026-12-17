<div align="center">
  <img src="assets/logo.png" alt="WaLite Logo" width="108" height="108" />
  <h1>WaLite</h1>
  <p><strong>~3 MB WhatsApp Desktop for Windows 11 — with EcoQoS RAM Trimming, Granular Privacy Blur & Lock Screen.</strong></p>

  <p>
    <a href="https://github.com/adiljeddiradja/walite/releases/latest">
      <img src="https://img.shields.io/badge/Download-Windows%2011%20(x64)-00A884?style=for-the-badge&logo=windows11&logoColor=white" alt="Download WaLite" />
    </a>
  </p>

  <p>
    <img src="https://img.shields.io/badge/Tauri-v2-24C8D8?style=flat-square&logo=tauri&logoColor=white" alt="Tauri v2" />
    <img src="https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=black" alt="Rust" />
    <img src="https://img.shields.io/badge/Binary-~3%20MB-00A884?style=flat-square" alt="Binary Size" />
    <img src="https://img.shields.io/badge/License-MIT-262B33?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## What Makes WaLite Different

Most desktop WhatsApp clients bundle a full browser runtime and stay heavy even when idle. **WaLite** is a pure **Rust + Tauri v2** wrapper around Windows 11's built-in **WebView2** engineered for low RAM, desktop ergonomics, and instant screen privacy:

| Feature | What It Does |
| :--- | :--- |
| **~3 MB Native Binary** | Zero Electron, zero Node.js runtime. Compiled with `opt-level = "z"`, LTO, and stripped symbols. |
| **Windows EcoQoS + RAM Trimming** | Minimizing to System Tray automatically enables **Windows Efficiency Mode** (green leaf in Task Manager) and calls `EmptyWorkingSet` recursively across WaLite and all `msedgewebview2.exe` child/grandchild processes—then restores full speed the instant you reopen it. |
| **Granular Privacy Blur** | Built-in left-rail **Privacy Panel** with hover-to-reveal toggles for names, profile pictures, last message previews, chat bubbles, media, and compose input (`Alt + Z`). |
| **Password Lock Screen & Auto-Lock** | Blur-lock the entire window instantly (`Alt + X`) or automatically after idle timeout, backed by a local SHA-256 hash. |
| **One-Click Sound Mute** | Mute/unmute all WhatsApp Web audio & notification chimes straight from the left rail. |
| **Native Tray & Persistent Session** | Close-to-tray (`X`), single-instance focus, saved window state, and persistent QR login in `%LOCALAPPDATA%\com.walite.desktop\webview`. |
| **Hardened by Default** | Minimal Tauri capabilities, strict `http`/`https`-only external link opening (blocks `file://`, `javascript:`, `ms-msdt:`, custom URIs), and DevTools disabled in release builds. |

## Keyboard Shortcuts

| Shortcut | Scope | Action |
| :--- | :--- | :--- |
| `Ctrl + Shift + W` | Global | Show / Hide and focus WaLite from any app |
| `Alt + Z` | Inside WaLite | Toggle **Overall Privacy Blur** |
| `Alt + X` | Inside WaLite | Engage **Lock Screen** immediately |
| `Esc` | Inside WaLite | Close the Privacy Panel |

## Download & Run

1. Go to [**Releases**](https://github.com/adiljeddiradja/walite/releases/latest) and download:
   - **`WaLite_x.x.x_x64-setup.exe`** / **`.msi`** — standard Windows installer, or
   - **`WaLite-portable-x64.exe`** — single portable executable, no install needed.
2. Launch WaLite and scan the WhatsApp Web QR code once. Your session stays logged in across restarts.

> Requires Windows 11 (x64) with Microsoft Edge WebView2 Runtime (pre-installed on Windows 11).

## Build from Source

```powershell
git clone https://github.com/adiljeddiradja/walite.git
cd walite/src-tauri

# Development
cargo run

# Standalone optimized binary (~3 MB)
cargo build --release
```

To package `.msi` and `.exe` (NSIS) installers locally:

```powershell
cargo install tauri-cli --version "^2"
cargo tauri build
```

## License

[MIT](LICENSE) — 100% official `web.whatsapp.com` client with zero protocol modification.
