(() => {
  if (window.self !== window.top || window.__WALITE_INITIALIZED__) return;
  window.__WALITE_INITIALIZED__ = true;

  const STYLE_ID = "walite-custom-css";
  const DOCK_ID = "walite-rail-dock";
  const SHIELD_ID = "walite-shield-btn";
  const MUTE_ID = "walite-mute-btn";
  const PANEL_ID = "walite-privacy-panel";
  const LOCK_ID = "walite-lock-overlay";
  const STORAGE_KEY = "walite_privacy_v1";

  const ICON_SHIELD =
    '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>';
  const ICON_SOUND_ON =
    '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>';
  const ICON_SOUND_OFF =
    '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/></svg>';

  const DEFAULT_STATE = {
    enabled: false,
    blurNames: true,
    blurPfp: true,
    blurPreview: true,
    blurMessages: true,
    blurMedia: true,
    blurInput: false,
    muted: false,
    autoLockEnabled: false,
    autoLockMinutes: 10,
    passwordHash: null,
    locked: false,
  };

  const BLUR_CLASS_MAP = [
    ["blurNames", "blur-names"],
    ["blurPfp", "blur-pfp"],
    ["blurPreview", "blur-preview"],
    ["blurMessages", "blur-messages"],
    ["blurMedia", "blur-media"],
    ["blurInput", "blur-input"],
  ];

  function loadState() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return { ...DEFAULT_STATE };
      const parsed = JSON.parse(raw);
      const merged = { ...DEFAULT_STATE, ...parsed };
      merged.autoLockMinutes = Math.max(1, Math.min(240, Number(merged.autoLockMinutes) || 10));
      if (!merged.passwordHash) merged.locked = false;
      return merged;
    } catch {
      return { ...DEFAULT_STATE };
    }
  }

  let state = loadState();
  let lastActivity = Date.now();
  let panelOpen = false;
  let pwdFormOpen = false;

  // Track active HTMLMediaElement & AudioContext instances for instant mute/unmute
  const trackedMedia = new Set();
  const trackedAudioCtx = new Set();

  function installAudioHooks() {
    const origPlay = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (...args) {
      trackedMedia.add(this);
      this.addEventListener("ended", () => trackedMedia.delete(this), { once: true });
      if (state.muted) {
        this.muted = true;
      }
      return origPlay.apply(this, args);
    };

    const OrigAudioCtx = window.AudioContext || window.webkitAudioContext;
    if (OrigAudioCtx) {
      const origResume = OrigAudioCtx.prototype.resume;
      OrigAudioCtx.prototype.resume = function (...args) {
        trackedAudioCtx.add(this);
        if (state.muted) {
          return Promise.resolve();
        }
        return origResume.apply(this, args);
      };

      const WrappedAudioCtx = function (...args) {
        const ctx = new OrigAudioCtx(...args);
        trackedAudioCtx.add(ctx);
        if (state.muted) {
          ctx.suspend().catch(() => {});
        }
        return ctx;
      };
      WrappedAudioCtx.prototype = OrigAudioCtx.prototype;
      window.AudioContext = WrappedAudioCtx;
      if (window.webkitAudioContext) window.webkitAudioContext = WrappedAudioCtx;
    }
  }

  function applyMuteState() {
    for (const el of document.querySelectorAll("audio, video")) {
      el.muted = !!state.muted;
    }
    for (const el of trackedMedia) {
      el.muted = !!state.muted;
    }
    for (const ctx of trackedAudioCtx) {
      if (state.muted) {
        ctx.suspend().catch(() => {});
      } else if (ctx.state === "suspended") {
        ctx.resume().catch(() => {});
      }
    }
  }

  installAudioHooks();

  function saveState() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    } catch {
      // Ignore storage quota / privacy mode errors
    }
  }

  async function sha256Hex(text) {
    const data = new TextEncoder().encode(text);
    const buf = await crypto.subtle.digest("SHA-256", data);
    return Array.from(new Uint8Array(buf))
      .map((b) => b.toString(16).padStart(2, "0"))
      .join("");
  }

  function ensureStyle() {
    if (document.getElementById(STYLE_ID)) return;
    const css = window.__WALITE_CSS__;
    if (!css) return;

    const target = document.head || document.documentElement;
    if (!target) return;

    const style = document.createElement("style");
    style.id = STYLE_ID;
    style.textContent = css;
    target.appendChild(style);
  }

  function hidePromoBanners(root) {
    if (!root || !root.querySelectorAll) return;

    const links = root.querySelectorAll('a[href*="whatsapp.com/download"]');
    for (const link of links) {
      const banner = link.closest('[role="region"], [role="banner"], aside');
      if (banner && !banner.querySelector("#pane-side, #main")) {
        banner.setAttribute("data-walite-promo", "true");
      }
    }

    // Also catch "Get WhatsApp for Windows" footer button rendered without an <a> link
    for (const el of root.querySelectorAll('button, [role="button"]')) {
      const txt = (el.textContent || "").trim();
      if (txt === "Get WhatsApp for Windows" || txt === "Download WhatsApp") {
        const container = el.parentElement;
        if (container && !container.querySelector("#pane-side, #main") && container.children.length <= 2) {
          container.setAttribute("data-walite-promo", "true");
        } else {
          el.setAttribute("data-walite-promo", "true");
        }
      }
    }
  }

  function applyBodyClasses() {
    const body = document.body;
    if (!body) return;
    body.classList.toggle("walite-privacy-on", !!state.enabled);
    for (const [key, cls] of BLUR_CLASS_MAP) {
      body.classList.toggle(cls, !!state[key]);
    }
  }

  function syncUI() {
    applyBodyClasses();
    applyMuteState();

    const shield = document.getElementById(SHIELD_ID);
    if (shield) {
      shield.classList.toggle("active", !!state.enabled);
    }

    const muteBtn = document.getElementById(MUTE_ID);
    if (muteBtn) {
      muteBtn.classList.toggle("muted", !!state.muted);
      muteBtn.innerHTML = state.muted ? ICON_SOUND_OFF : ICON_SOUND_ON;
      muteBtn.title = state.muted ? "Unmute WhatsApp sound" : "Mute WhatsApp sound";
      muteBtn.setAttribute("aria-label", muteBtn.title);
    }

    const panel = document.getElementById(PANEL_ID);
    if (panel) {
      panel.classList.toggle("open", panelOpen && !state.locked);

      const badge = panel.querySelector("[data-wl-badge]");
      if (badge) {
        badge.textContent = state.enabled ? "ON" : "OFF";
        badge.classList.toggle("on", !!state.enabled);
      }

      for (const key of [
        "enabled",
        "blurNames",
        "blurPfp",
        "blurPreview",
        "blurMessages",
        "blurMedia",
        "blurInput",
        "muted",
        "autoLockEnabled",
      ]) {
        const input = panel.querySelector(`input[data-wl-key="${key}"]`);
        if (input) input.checked = !!state[key];
      }

      for (const row of panel.querySelectorAll("[data-wl-subrow]")) {
        row.classList.toggle("dimmed", !state.enabled);
      }

      const minInput = panel.querySelector("[data-wl-minutes]");
      if (minInput && document.activeElement !== minInput) {
        minInput.value = String(state.autoLockMinutes);
      }

      const pwdToggleBtn = panel.querySelector("[data-wl-pwd-toggle]");
      if (pwdToggleBtn) {
        pwdToggleBtn.textContent = state.passwordHash
          ? "Change lock screen password"
          : "Set lock screen password";
      }

      const pwdForm = panel.querySelector("[data-wl-pwd-form]");
      if (pwdForm) {
        pwdForm.classList.toggle("open", pwdFormOpen);
        const curInput = pwdForm.querySelector("[data-wl-pwd-current]");
        if (curInput) {
          curInput.style.display = state.passwordHash ? "block" : "none";
        }
      }
    }

    const overlay = document.getElementById(LOCK_ID);
    if (overlay) {
      const shouldLock = !!(state.locked && state.passwordHash);
      overlay.classList.toggle("locked", shouldLock);
      if (shouldLock) {
        const unlockInput = overlay.querySelector("[data-wl-unlock-input]");
        if (unlockInput) setTimeout(() => unlockInput.focus(), 30);
      }
    }
  }

  function setPanelMsg(text, ok = false) {
    const msg = document.querySelector(`#${PANEL_ID} [data-wl-pwd-msg]`);
    if (!msg) return;
    msg.textContent = text;
    msg.classList.toggle("ok", ok);
  }

  function lockScreen() {
    if (!state.passwordHash) {
      panelOpen = true;
      pwdFormOpen = true;
      syncUI();
      setPanelMsg("Set a lock password first.");
      const newInput = document.querySelector(`#${PANEL_ID} [data-wl-pwd-new]`);
      if (newInput) newInput.focus();
      return;
    }
    state.locked = true;
    panelOpen = false;
    saveState();
    syncUI();
  }

  function toggleMasterBlur() {
    if (state.locked) return;
    state.enabled = !state.enabled;
    saveState();
    syncUI();
  }

  function toggleMute() {
    if (state.locked) return;
    state.muted = !state.muted;
    saveState();
    syncUI();
  }

  function createRailDock() {
    const dock = document.createElement("div");
    dock.id = DOCK_ID;

    const shieldBtn = document.createElement("button");
    shieldBtn.id = SHIELD_ID;
    shieldBtn.className = "wl-rail-btn";
    shieldBtn.type = "button";
    shieldBtn.title = "WaLite Privacy Control (Alt+Z: Blur, Alt+X: Lock)";
    shieldBtn.setAttribute("aria-label", "Privacy Control");
    shieldBtn.innerHTML = ICON_SHIELD;
    shieldBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      panelOpen = !panelOpen;
      if (!panelOpen) {
        pwdFormOpen = false;
        setPanelMsg("");
      }
      syncUI();
    });

    const muteBtn = document.createElement("button");
    muteBtn.id = MUTE_ID;
    muteBtn.className = "wl-rail-btn";
    muteBtn.type = "button";
    muteBtn.innerHTML = ICON_SOUND_ON;
    muteBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      toggleMute();
    });

    dock.appendChild(shieldBtn);
    dock.appendChild(muteBtn);
    return dock;
  }

  function switchRow(key, label, kbd, opts = {}) {
    const { isMaster = false, isSub = false } = opts;
    return `
      <div class="wl-row ${isMaster ? "master" : ""}" ${isSub ? "data-wl-subrow" : ""}>
        <span class="wl-label">${label}${kbd ? ` <span class="wl-kbd">${kbd}</span>` : ""}</span>
        <label class="wl-switch">
          <input type="checkbox" data-wl-key="${key}">
          <span class="wl-slider"></span>
        </label>
      </div>
    `;
  }

  function createPrivacyPanel() {
    const panel = document.createElement("div");
    panel.id = PANEL_ID;
    panel.innerHTML = `
      <div class="wl-header">
        <span class="wl-title">Privacy Control</span>
        <span class="wl-badge" data-wl-badge>OFF</span>
      </div>
      ${switchRow("enabled", "Overall Switch", "Alt+Z", { isMaster: true })}
      ${switchRow("blurNames", "Users / Group names", null, { isSub: true })}
      ${switchRow("blurPfp", "Profile pictures", null, { isSub: true })}
      ${switchRow("blurPreview", "Last messages preview", null, { isSub: true })}
      ${switchRow("blurMessages", "All messages in chat", null, { isSub: true })}
      ${switchRow("blurMedia", "Media preview", null, { isSub: true })}
      ${switchRow("blurInput", "Text input", null, { isSub: true })}
      <div class="wl-divider"></div>
      ${switchRow("muted", "Mute WhatsApp sound")}
      <div class="wl-row">
        <span class="wl-label">Auto lock screen</span>
        <div class="wl-autolock-ctrl">
          <input class="wl-num-input" type="number" min="1" max="240" value="10" data-wl-minutes aria-label="Auto lock minutes">
          <span class="wl-unit">min</span>
          <label class="wl-switch">
            <input type="checkbox" data-wl-key="autoLockEnabled">
            <span class="wl-slider"></span>
          </label>
        </div>
      </div>
      <button type="button" class="wl-btn primary" data-wl-lock-btn>
        Lock screen <span class="wl-kbd">Alt+X</span>
      </button>
      <button type="button" class="wl-btn ghost" data-wl-pwd-toggle>
        Set lock screen password
      </button>
      <form class="wl-pwd-form" data-wl-pwd-form>
        <input class="wl-input" type="password" placeholder="Current password" autocomplete="off" data-wl-pwd-current>
        <input class="wl-input" type="password" placeholder="New password" autocomplete="off" data-wl-pwd-new>
        <input class="wl-input" type="password" placeholder="Confirm password" autocomplete="off" data-wl-pwd-confirm>
        <button type="submit" class="wl-btn">Save password</button>
        <div class="wl-msg" data-wl-pwd-msg></div>
      </form>
    `;

    panel.addEventListener("click", (e) => e.stopPropagation());

    panel.addEventListener("change", (e) => {
      const target = e.target;
      if (!(target instanceof HTMLInputElement)) return;
      const key = target.getAttribute("data-wl-key");
      if (key && key in state) {
        if (key === "autoLockEnabled" && target.checked && !state.passwordHash) {
          target.checked = false;
          pwdFormOpen = true;
          syncUI();
          setPanelMsg("Set a lock password before enabling auto lock.");
          return;
        }
        state[key] = target.checked;
        lastActivity = Date.now();
        saveState();
        syncUI();
      } else if (target.hasAttribute("data-wl-minutes")) {
        const val = Math.max(1, Math.min(240, parseInt(target.value, 10) || 10));
        state.autoLockMinutes = val;
        target.value = String(val);
        saveState();
      }
    });

    panel.querySelector("[data-wl-lock-btn]").addEventListener("click", () => {
      lockScreen();
    });

    panel.querySelector("[data-wl-pwd-toggle]").addEventListener("click", () => {
      pwdFormOpen = !pwdFormOpen;
      setPanelMsg("");
      syncUI();
    });

    panel.querySelector("[data-wl-pwd-form]").addEventListener("submit", async (e) => {
      e.preventDefault();
      const curEl = panel.querySelector("[data-wl-pwd-current]");
      const newEl = panel.querySelector("[data-wl-pwd-new]");
      const cfmEl = panel.querySelector("[data-wl-pwd-confirm]");

      if (state.passwordHash) {
        const curHash = await sha256Hex(curEl.value);
        if (curHash !== state.passwordHash) {
          setPanelMsg("Current password is incorrect.");
          return;
        }
      }

      const nextPwd = newEl.value;
      if (nextPwd.length < 4) {
        setPanelMsg("Password must be at least 4 characters.");
        return;
      }
      if (nextPwd !== cfmEl.value) {
        setPanelMsg("Passwords do not match.");
        return;
      }

      state.passwordHash = await sha256Hex(nextPwd);
      saveState();
      curEl.value = "";
      newEl.value = "";
      cfmEl.value = "";
      setPanelMsg("Password saved.", true);
      syncUI();
    });

    return panel;
  }

  function createLockOverlay() {
    const overlay = document.createElement("div");
    overlay.id = LOCK_ID;
    overlay.innerHTML = `
      <form class="wl-lock-card" data-wl-unlock-form>
        <div class="wl-lock-icon">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>
        </div>
        <h2 class="wl-lock-title">WaLite Locked</h2>
        <p class="wl-lock-sub">Enter your password to continue</p>
        <input class="wl-input" type="password" placeholder="Password" autocomplete="off" data-wl-unlock-input>
        <button type="submit" class="wl-btn primary">Unlock</button>
        <div class="wl-msg" data-wl-unlock-msg></div>
      </form>
    `;

    const form = overlay.querySelector("[data-wl-unlock-form]");
    const input = overlay.querySelector("[data-wl-unlock-input]");
    const msg = overlay.querySelector("[data-wl-unlock-msg]");

    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      if (!state.passwordHash) {
        state.locked = false;
        saveState();
        syncUI();
        return;
      }
      const hash = await sha256Hex(input.value);
      if (hash === state.passwordHash) {
        state.locked = false;
        lastActivity = Date.now();
        input.value = "";
        msg.textContent = "";
        saveState();
        syncUI();
      } else {
        msg.textContent = "Incorrect password.";
        input.select();
      }
    });

    return overlay;
  }

  function ensureUI() {
    ensureStyle();
    const root = document.body || document.documentElement;
    if (!root) return;

    if (!document.getElementById(DOCK_ID)) {
      root.appendChild(createRailDock());
    }
    if (!document.getElementById(PANEL_ID)) {
      root.appendChild(createPrivacyPanel());
    }
    if (!document.getElementById(LOCK_ID)) {
      root.appendChild(createLockOverlay());
    }
    syncUI();
  }

  function init() {
    ensureUI();
    hidePromoBanners(document);

    // Close panel when clicking outside
    document.addEventListener("click", () => {
      if (panelOpen) {
        panelOpen = false;
        pwdFormOpen = false;
        syncUI();
      }
    });

    // Track user activity for Auto-Lock
    const markActive = () => {
      if (!state.locked) lastActivity = Date.now();
    };
    window.addEventListener("mousemove", markActive, { passive: true });
    window.addEventListener("keydown", markActive, { passive: true });
    window.addEventListener("click", markActive, { passive: true });

    setInterval(() => {
      if (state.autoLockEnabled && !state.locked && state.passwordHash) {
        const limitMs = Math.max(1, state.autoLockMinutes) * 60 * 1000;
        if (Date.now() - lastActivity >= limitMs) {
          lockScreen();
        }
      }
    }, 5000);

    // Keep style, UI, body classes, mute state, and promo hiding intact across SPA re-renders
    const observer = new MutationObserver((mutations) => {
      if (
        !document.getElementById(STYLE_ID) ||
        !document.getElementById(DOCK_ID) ||
        !document.getElementById(PANEL_ID) ||
        !document.getElementById(LOCK_ID)
      ) {
        ensureUI();
      }
      if (document.body && state.enabled && !document.body.classList.contains("walite-privacy-on")) {
        applyBodyClasses();
      }
      for (const mutation of mutations) {
        for (const node of mutation.addedNodes) {
          if (node.nodeType === Node.ELEMENT_NODE) {
            hidePromoBanners(node);
            if (state.muted && (node.tagName === "AUDIO" || node.tagName === "VIDEO")) {
              node.muted = true;
            }
          }
        }
      }
    });

    observer.observe(document.documentElement, {
      childList: true,
      subtree: true,
    });
  }

  // Keyboard shortcuts: Alt+Z (toggle blur), Alt+X (lock screen), Escape (close panel)
  window.addEventListener(
    "keydown",
    (e) => {
      if (state.locked) {
        const overlay = document.getElementById(LOCK_ID);
        if (overlay && !overlay.contains(e.target)) {
          e.preventDefault();
          e.stopPropagation();
        }
        return;
      }

      if (e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey) {
        if (e.code === "KeyZ") {
          e.preventDefault();
          e.stopPropagation();
          toggleMasterBlur();
          return;
        }
        if (e.code === "KeyX") {
          e.preventDefault();
          e.stopPropagation();
          lockScreen();
          return;
        }
      }

      if (e.ctrlKey && e.shiftKey && !e.altKey && !e.metaKey && e.code === "KeyP") {
        e.preventDefault();
        e.stopPropagation();
        toggleMasterBlur();
        return;
      }

      if (e.key === "Escape" && panelOpen) {
        panelOpen = false;
        pwdFormOpen = false;
        syncUI();
      }
    },
    true
  );

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init, { once: true });
  } else {
    init();
  }
})();
