<div align="center">
  <img src="assets/logo.png" alt="WaLite Logo" width="112" height="112" />
  <h1>WaLite</h1>
  <p><strong>Minimalist, ultra-lightweight WhatsApp Desktop client for Windows 11</strong></p>
  <p>Built with pure <strong>Tauri v2 (Rust)</strong> and native <strong>Microsoft Edge WebView2</strong> — no Electron, no Node.js runtime, no bloat.</p>

  <p>
    <img src="https://img.shields.io/badge/Tauri-v2-24C8D8?style=flat-square&logo=tauri&logoColor=white" alt="Tauri v2" />
    <img src="https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=black" alt="Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20x64-0078D6?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11" />
    <img src="https://img.shields.io/badge/Binary-~3%20MB-00A884?style=flat-square" alt="Binary Size" />
    <img src="https://img.shields.io/badge/License-MIT-262B33?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## Why WaLite?

Official desktop chat clients and Electron wrappers routinely consume hundreds of megabytes of RAM and tens of megabytes of disk space just to render a web app. **WaLite** wraps the official `https://web.whatsapp.com` directly using Windows 11's built-in **WebView2** engine and a tiny ~3 MB Rust binary—giving you native desktop integration, aggressive background memory savings, and built-in privacy tools without touching the WhatsApp protocol.

## Features

- **Ultra-Lightweight Footprint (~3 MB binary)** — Compiled with `opt-level = "z"`, LTO, and symbol stripping; zero Node.js or frontend framework overhead.
- **Windows Efficiency Mode (EcoQoS) & RAM Trimming** — Automatically engages Windows EcoQoS (`ProcessPowerThrottling`), lowers background priority, and trims working-set memory across WaLite and its WebView2 child processes when minimized to the System Tray, then restores full speed the instant you bring it back.
- **Persistent Session Storage** — Stores WebView2 cookies, `localStorage`, and `IndexedDB` in `%LOCALAPPDATA%\com.walite.desktop\webview` so you never have to re-scan the QR code after restarting.
- **Native Desktop Integration**
  - **Close to System Tray** — Clicking `X` hides WaLite to the tray so notifications keep arriving.
  - **Tray Controls** — Left-click toggles `Show / Hide`; right-click opens `Show / Hide`, `Reload`, and `Quit`.
  - **Single Instance** — Launching WaLite while it is already running focuses the existing window.
  - **Window State Persistence** — Remembers your last window size, position, and maximized state.
  - **External Link Handling** — Links outside `whatsapp.com` / `whatsapp.net` open cleanly in your default Windows browser.
- **Dark Minimalist UI** — Deep high-contrast dark surfaces (`#0b0d10` / `#111418`), thin minimalist scrollbars, and automatic hiding of promotional download banners.
- **Built-in Privacy Control & Lock Screen** (accessible from the left navigation rail):
  - **Granular Hover-to-Reveal Blur** — Independently blur contact/group names, profile pictures, last message previews, chat bubbles, media previews, and the compose input box; hover any item to reveal it temporarily.
  - **One-Click Mute / Unmute** — Instantly silence WhatsApp Web sounds from the left rail or Privacy Panel.
  - **Password Lock Screen & Auto-Lock** — Blur-lock the entire window manually or after an idle timeout (default 10 minutes), protected by a locally stored SHA-256 password hash.

## Keyboard Shortcuts

| Shortcut | Scope | Action |
| :--- | :--- | :--- |
| `Ctrl + Shift + W` | Global (from any app) | Show / Hide and focus WaLite |
| `Alt + Z` *(or `Ctrl + Shift + P`)* | Inside WaLite | Toggle **Overall Privacy Blur** |
| `Alt + X` | Inside WaLite | Engage **Lock Screen** immediately |
| `Esc` | Inside WaLite | Close the Privacy Panel |

## Installation

### Download Prebuilt Binary

1. Download the latest `walite.exe` from the [GitHub Releases](https://github.com/adiljeddiradja/walite/releases) page.
2. Run `walite.exe` (Windows 11 includes the required WebView2 Runtime out of the box).
3. Scan the WhatsApp Web QR code once — your session is saved locally.

### Build from Source

**Prerequisites:**
- Windows 11 (x64) with Microsoft Edge WebView2 Runtime
- [Rust toolchain](https://rustup.rs/) + Visual Studio C++ Build Tools
- *(Optional, for `.msi` / `.exe` NSIS installers)* Tauri CLI v2: `cargo install tauri-cli --version "^2"`

```powershell
git clone https://github.com/adiljeddiradja/walite.git
cd walite

# Run in development mode
cd src-tauri
cargo run

# Build optimized standalone release binary (~3 MB)
cargo build --release
# Output: src-tauri/target/release/walite.exe
```

To build Windows `.msi` and `.exe` (NSIS) installers:

```powershell
cargo tauri build
```

## Project Structure

```text
walite/
├── assets/
│   └── logo.png                  # Repository emblem
├── doc/
│   └── prd---walite-desktop.md   # Product Requirements Document
├── src-tauri/
│   ├── capabilities/
│   │   └── default.json          # Tauri v2 capability permissions
│   ├── icons/                    # Multi-size .ico and .png app icons
│   ├── src/
│   │   ├── assets/
│   │   │   ├── custom.css        # Dark minimalist theme & granular blur rules
│   │   │   └── inject.js         # Privacy panel, sound mute, lock screen & observer
│   │   ├── lib.rs                # Tauri setup, tray, hotkey, single-instance & opener
│   │   ├── main.rs               # Windows entry point
│   │   └── memory.rs             # Windows EcoQoS & working-set memory trimmer
│   ├── build.rs                  # Tauri build script with icon change tracking
│   ├── Cargo.toml                # Rust dependencies & size-optimized release profile
│   └── tauri.conf.json           # App metadata & Windows bundler configuration
├── LICENSE
└── README.md
```

## Security & Privacy

- **Zero WhatsApp Protocol Modification** — WaLite loads the official `https://web.whatsapp.com` directly with no third-party servers or proxies.
- **Local-Only Data** — Session storage stays in `%LOCALAPPDATA%\com.walite.desktop\webview`; privacy settings and the SHA-256 lock screen hash stay in browser `localStorage`.

## License

Released under the [MIT License](LICENSE).
