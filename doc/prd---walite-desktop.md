# Product Requirements Document (PRD): Minimalist WhatsApp Desktop (Tauri v2 + Rust)

## 1. Ringkasan Proyek

* **Nama Proyek:** WaLite *(opsional, bisa diganti sesuai selera)*
* **Platform Target:** Windows 11 (64-bit)
* **Tujuan Utama:** Membangun *client* desktop WhatsApp pribadi yang jauh lebih ringan daripada aplikasi resmi/Electron dengan memanfaatkan **Tauri v2 (Rust)** dan **WebView2** bawaan OS, dilengkapi integrasi *native* desktop dan tampilan minimalis tanpa risiko *banned*.
* **Pendekatan Teknis:** Membungkus `https://web.whatsapp.com` secara aman menggunakan *engine* WebView2 dengan *User-Agent* browser modern, ditambah injeksi skrip lokal untuk kustomisasi UI dan fitur OS.

---

## 2. Tech Stack & Dependensi

* **Core Framework:** Tauri v2 (Rust)
* **Web Engine:** Microsoft Edge WebView2 (bawaan Windows 11)
* **Frontend / UI Layer:** Tanpa *framework* berat (tidak perlu React/Vue). Menggunakan konfigurasi URL eksternal langsung di `tauri.conf.json` + file lokal `custom.css` dan `inject.js` yang disuntikkan via Rust.
* **Tauri Plugins:**
  * `tauri-plugin-global-shortcut` — Pintasan keyboard global.
  * `tauri-plugin-notification` — Integrasi notifikasi *native* Windows.
  * `tauri-plugin-window-state` — Menyimpan & memulihkan ukuran serta posisi jendela terakhir.
  * `tauri-plugin-autostart` *(opsional)* — Menjalankan aplikasi otomatis saat Windows menyala.

---

## 3. Spesifikasi Fungsional (Functional Requirements)

### A. Core Wrapper & Manajemen Sesi (P0 - Wajib)

1. **Direct Web Loading:** Aplikasi langsung memuat `https://web.whatsapp.com` saat dibuka.
2. **User-Agent Spoofing:** Mengatur *User-Agent* WebView2 ke versi Chrome/Edge Windows terbaru agar WhatsApp Web tidak menampilkan pesan *"WhatsApp works with Google Chrome..."* atau memblokir akses.
3. **Persistent Storage:** Data *cookies*, *localStorage*, dan *IndexedDB* wajib tersimpan secara permanen di direktori lokal aplikasi (`%LOCALAPPDATA%`) agar pengguna tidak perlu scan QR Code ulang setiap kali aplikasi ditutup.
4. **External Link Handling:** Setiap tautan eksternal (di luar domain `whatsapp.com`) yang diklik di dalam chat harus terbuka di browser default OS, bukan di dalam jendela aplikasi.

### B. Integrasi Desktop & Background Mode (P0 - Wajib)

1. **Minimize to System Tray:** Mengklik tombol tutup (`X`) tidak mematikan proses aplikasi, melainkan menyembunyikan jendela ke *System Tray* agar pesan tetap masuk di latar belakang.
2. **Tray Context Menu:** Klik kanan pada ikon di *System Tray* menampilkan menu:
   * `Show / Hide` (toggle jendela)
   * `Reload` (muat ulang halaman jika koneksi macet)
   * `Quit` (keluar sepenuhnya dari aplikasi)
3. **Tray Left-Click:** Klik kiri (atau *double-click*) pada ikon tray langsung memunculkan dan memfokuskan jendela aplikasi.
4. **Global Hotkey:** Menekan `Ctrl + Shift + W` dari aplikasi mana pun akan langsung memunculkan atau menyembunyikan jendela WhatsApp.
5. **Single Instance:** Mencegah aplikasi terbuka dua kali; jika pengguna membuka aplikasi saat sudah berjalan di *tray*, cukup tampilkan jendela yang sudah ada.

### C. Kustomisasi UI & Estetika (P1 - Prioritas Tinggi)

1. **Custom CSS Injection:** Rust secara otomatis menyuntikkan file `custom.css` saat *page load* untuk:
   * Mengaktifkan tampilan **Dark Minimalist** dengan kontras tinggi dan warna latar yang lebih bersih/pekat.
   * Mengubah *scrollbar* menjadi tipis dan minimalis.
   * Menyembunyikan elemen pengganggu (*banner* promosi "Get WhatsApp for Windows", tombol *download app*, dll.).
2. **Window State Persistence:** Mengingat ukuran, posisi, dan status *maximized* jendela terakhir kali ditutup.

### D. Fitur Tambahan / Phase 2 (P2 - Opsional)

1. **Privacy Blur Mode:** Pintasan keyboard (misalnya `Ctrl + Shift + P`) untuk memburamkan (*blur*) daftar chat dan isi pesan secara instan saat layar sedang dilihat orang lain; hilang saat kursor diarahkan (*hover*) atau ditekan ulang.
2. **Unread Badge:** Menampilkan indikator titik/angka pesan belum terbaca pada ikon *Taskbar* atau *System Tray*.

---

## 4. Spesifikasi Non-Fungsional (Non-Functional Requirements)

| Metrik | Target |
| :--- | :--- |
| **Konsumsi RAM (Idle)** | < 250 MB (jauh di bawah Electron/Browser penuh) |
| **Ukuran Installer (.msi / .exe)** | < 10 MB |
| **Cold Start Time** | < 2 detik hingga jendela muncul |
| **Keamanan Akun** | 0% modifikasi protokol WhatsApp (murni *web client* resmi) |

---

## 5. Struktur Direktori Proyek

```text
walite-desktop/
├── src-tauri/
│   ├── icons/                # Ikon aplikasi (.ico, .png) & ikon System Tray
│   ├── src/
│   │   ├── main.rs           # Entry point
│   │   ├── lib.rs            # Setup Tauri, Tray, Hotkey, Window events, & CSS Injection
│   │   └── assets/
│   │       ├── custom.css    # Styling minimalis & dark mode override
│   │       └── inject.js     # Script injeksi CSS & handler link eksternal
│   ├── Cargo.toml            # Dependensi Rust & Tauri plugins
│   └── tauri.conf.json       # Konfigurasi jendela, User-Agent, & keamanan
└── README.md
```

---

## 6. Kriteria Keberhasilan (Acceptance Criteria)

* \[ \] Aplikasi berhasil dibuka di Windows 11 dan langsung menampilkan QR Code WhatsApp Web tanpa peringatan browser tidak didukung.
* \[ \] Setelah login via QR Code, aplikasi ditutup penuh (`Quit`) dan dibuka lagi: sesi chat langsung terbuka tanpa perlu scan ulang.
* \[ \] Klik tombol `X` menyembunyikan jendela ke *System Tray*, dan notifikasi pesan baru tetap muncul di Windows Notification Center.
* \[ \] Menekan `Ctrl + Shift + W` berhasil menampilkan/menyembunyikan jendela dari aplikasi lain.
* \[ \] Klik tautan (misalnya link YouTube/Google) di dalam chat membukanya di browser bawaan Windows, bukan menggantikan halaman WhatsApp.
* \[ \] *Custom CSS* berhasil diterapkan (tampilan bersih, *scrollbar* tipis, tidak ada banner promosi aplikasi resmi).