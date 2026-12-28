# Gauss — Keyboard Tester Guide

Thank you for helping test **Gauss** on your keyboard! Currently only the **Akko MOD007S V3 HE / MOD007 Year of the Dragon V2 (`dev_id 2704`)** is 100% proven on physical hardware. Every other board in [COMPATIBILITY.md](COMPATIBILITY.md) is staged from protocol specs and needs real-hardware reports like yours to be verified and promoted to **Proven**.

---

## Before You Start

> [!IMPORTANT]
> **Safety & Recovery:** On experimental boards, Gauss runs strictly in **config-only mode** — it **never flashes firmware** and **never enters bootloader mode**. Worst case if a setting writes strangely, you can immediately restore your keyboard using its hardware factory-reset shortcut (usually `Fn + ~` or `Fn + Esc`, depending on your board) or by re-applying a profile in the official Akko/MonsGeek driver.

1. **Choose how to run Gauss:**
   - **Web App (Zero-Install):** Open [https://itzbrooksftw.github.io/gauss/](https://itzbrooksftw.github.io/gauss/) in **Chrome**, **Edge**, or **Brave** (Firefox/Safari do not support WebHID).
   - **Web + Gauss Helper (Windows):** Adds Auto-Profile, Analog Gamepad Mode, Rotary Knob Filter, and System Tray to the Web App.
   - **Gauss Desktop (`Gauss-Setup.exe`, Windows):** Standalone native app with all features built in.
2. **Enable Experimental HE Boards:**
   - On the **Connect** screen (before connecting), turn **ON** the **Experimental HE Boards** toggle if your keyboard is listed under *Experimental* in [COMPATIBILITY.md](COMPATIBILITY.md).
3. **Start with USB Wired:**
   - Always run **Phase 1 (Read-Only)** over a **USB cable** first. If your board is tri-mode (2.4 GHz / Bluetooth), test wireless in Phase 3 after wired checks pass.

---

## Testing Checklist

### Phase 1 — Read-Only Checks *(zero writes to your keyboard)*
- [ ] **Connection:** Connects cleanly without timeouts or errors.
- [ ] **Identity & Layout:** Correct model name, form factor (`60%` / `65%` / `75%` / `TKL` / `98%` / `100%`), and physical layout (`ANSI` / `ISO` / `JIS`).
- [ ] **Key Matrix Alignment:** Go to **Diagnostics → Live Key Test** (USB wired) and press every physical key. Note any swapped, unmapped, or missing keys — especially `Enter`, `Backspace`, `ISO #/~`, `\|`, arrows, `Calc`, or rotary knob turn/press.
- [ ] **Live Analog Travel:** Pressing a magnetic key slowly from top to bottom smoothly animates live travel (`0.00 mm` → bottom-out).
- [ ] **Existing Settings Readback:** Current onboard profile (`P1–P4`), actuation/RT values, polling rate (if supported), RGB mode/brightness/color, and Side LED (if equipped) match what is currently on your keyboard.
- [ ] **Unsupported Features Hidden:** Controls your board doesn't have are cleanly hidden (e.g., no Screen tab without a screen, no Side LED without side strips, no Knob Filter without a knob, `P1–P2` on 2-profile boards, no Fn2 on Fn1-only boards).

### Phase 2 — Safe, Reversible Writes
- [ ] **Profile Switching:** Switch between onboard profiles (`P1` ↔ `P2`…`P4`) and verify the keyboard switches and reads back correctly.
- [ ] **M1 V5 TMR receiver notifications (4212, 3151:5038)** — Use the onboard shortcut with the editor unfocused and again with Desktop or Helper in the tray. Give P1 and P2 different lighting. Press the shortcut for P2, then return to P1 while P2 settings are still loading. Repeat after both profiles have loaded once and with a switch started from the editor. Verify the last shortcut wins without refocusing, the lights and active slot agree, and the next visit to P2 shows all its key settings. Verify USB travel and gamepad controls remain unavailable over the receiver. With the optional notification collection unavailable, check that normal profile readback still works.
- [ ] **Per-profile lighting (optional)** — Open Lighting and enable Per-profile lighting above Profile Indicator LED. Edit P1 and P2 directly in Lighting, using a custom paint layout and an effect. Switch back and forth without saving to the Library. Check brightness, colors, and that other settings stay intact. Disable and re-enable the option to verify both layouts survive.
- [ ] **Low Memory tray reopen (Desktop)** — With per-profile lighting enabled, close to the tray and switch profiles using the keyboard. Reopen immediately, then repeat after the lighting changes. Confirm the same keyboard and correct profile reappear without manually connecting. Repeat with Auto-connect disabled.
- [ ] **Wireless profile refresh (RongYuan 2.4 GHz)** — Switch P1 → P2 → P1. Check that the selected profile updates while editing is disabled, then verify the lighting, key assignments and switch settings. Revisit an edited profile, use Refresh and confirm the values still match. Try switching back with a keyboard shortcut while a profile is loading and check the final lighting.
- [ ] **Background profile shortcuts (RongYuan USB and compatible 2.4 GHz receivers)** — Choose two visibly different profiles. Switch both ways using the keyboard while another app has focus, then with Desktop in the tray (Low Memory and Instant Reopen) or Helper running after closing the tab. Check that the lighting follows within a few seconds without focusing Gauss. Reopen immediately after a switch and verify the keyboard stays on the new profile. Repeat with the Profile Indicator enabled on a custom layout. Switch back quickly and verify that the final slot and indicator agree. Check that the lighting updates before the editor finishes loading the keymap and that an unfocused, visible editor catches up. Repeat after waking a wireless keyboard. Check that the extra polls stop with the feature disabled, on Bluetooth and on legacy receivers.
- [ ] **Desktop zoom** — On the connection screen and in the editor, try Ctrl +, Ctrl -, Ctrl 0 and the title bar controls. Check the numpad and the 80% and 200% limits. At 125%–200%, check that the keyboard and settings can both be reached. Check the actuation and Rapid Trigger values together on a key. Hover the corner keys and each knob action and verify the details are legible and stay in the window. Close and reopen the editor and verify the scale is retained. The tray and OSD should keep their original size.
- [ ] **Background switching (Windows)** — Repeat with the web tab closed and Helper running, then separately with Desktop in the tray. Check tray, hardware and automatic switches. Verify Profile Indicator LED overlays the active key without changing the saved paint.
- [ ] **Animated lighting** — Select Breathing with Profile Indicator LED off. No indicator notice should appear. Enable the indicator and check that the note names the effect. Disable the indicator again and verify that Breathing continues unchanged.
- [ ] **Main RGB:** Change effect, brightness, speed, and color — verify speed and brightness aren't swapped and white/colors look right.
- [ ] **Per-Key RGB:** Paint a few keys (left-click paint, right-click erase) and confirm the exact physical keys light up.
- [ ] **Side LED Strip *(if equipped)*:** Change mode, brightness, and color and confirm the side lightbars update.
- [ ] **Actuation & Rapid Trigger:** Change actuation on **one test key** (e.g., `1.0 mm` → `2.5 mm`), verify the trigger point physically moves, then unplug/replug to confirm it saved.
- [ ] **Undo / Redo (`Ctrl+Z` / `Ctrl+Y`):** Undo a setting change and confirm the keyboard reverts.

### Phase 3 — Advanced & Board-Specific Features *(test what applies to your board)*
- [ ] **Keymap Remap:** Remap 1 key on **Base** and 1 key on **Fn1** (and **Fn2** if supported), verify it works, then click **Restore Default** on that key.
- [ ] **Advanced Keys:** Test **SOCD**, **Mod-Tap** (check if the hold delay feels accurate), **Toggle**, or **DKS** on 1–2 keys, then clear them.
- [ ] **Macros:** Record/save a short macro to `M1`, bind it to a key, verify playback, then clear it.
- [ ] **Hybrid Mechanical Switch *(TMR / MOD68 only)*:** Verify mechanical switches show `MX`, disable magnetic controls, and are excluded from calibration counts.
- [ ] **Onboard Screen *(screen boards only)*:** Test **Sync Clock**, **Language**, and **Test Pattern** upload.
- [ ] **Hall Calibration *(USB Wired only)*:** Open **Diagnostics → Start Guided Calibration**, verify Step 1 resting capture completes and Step 2 keys turn green on bottom-out, then save.
- [ ] **Wireless *(tri-mode boards only)*:** Test `2.4 GHz` dongle and/or `Bluetooth` — check battery % badge, sleep/wake recovery, and confirm wireless guards (Live Key Test & Calibration disabled on wireless).
- [ ] **Desktop / Helper Native Features *(Windows `.exe` only)*:** Test **Auto-Profile** alt-tab switching, **Analog Gamepad Mode** (wired), **Rotary Knob 2:1 Filter** (if knobbed), and the **System Tray** popup.

---

## How to Open an Issue on GitHub

You don't need any coding or Git experience to submit a report — even a **"everything worked!"** report is super valuable so we can mark your keyboard as **✅ Proven** in [COMPATIBILITY.md](COMPATIBILITY.md).

### Option A — Fastest Way (Directly Inside Gauss)
1. While your keyboard is connected in Gauss, click the **Report Issue** (bug icon) button in the **bottom-left sidebar** — or go to the **About** tab and click **Report Issue**.
2. GitHub will open in your browser with your **Keyboard Model, `dev_id`, Firmware Version, `VID:PID`, Connection Mode, and App Mode already filled in**.
3. Sign in to GitHub (a free account takes ~30 seconds if you don't have one).
4. Check off the features you tested, describe anything that didn't work (or write `"Everything worked!"`), paste any logs/screenshots, and click **Create**.

### Option B — Manually on GitHub
1. Open **[New Issue on GitHub](https://github.com/ItzBrooksFTW/gauss/issues/new/choose)** and sign in.
2. Pick the right template:
   - **Keyboard Test Report** — for reporting how Gauss worked on your keyboard (both working and broken reports!).
   - **Bug Report** — for general UI, Desktop App, or Gauss Helper bugs.
3. Fill in your board details and click **Create**.

---

## Where to Find Useful Debug Info

If something didn't work, attaching these details helps fix it much faster:

1. **System & Board Info (`dev_id`, `VID:PID`, Firmware Version):**
   - Go to **About** in Gauss and click **Copy System Info**, then paste it into the GitHub issue.
2. **Packet / Protocol Log:**
   - Click the **Terminal (`>_`)** icon in the bottom-left sidebar of Gauss to open the **Hex Packet Log**.
   - Reproduce the issue, then copy the relevant lines (or take a screenshot) and paste them into the issue.
3. **Browser Console Errors *(Web App only)*:**
   - Press **`F12`** in Chrome/Edge → click the **Console** tab → screenshot or copy any red error messages.
4. **Screenshots:**
   - You can paste screenshots (`Ctrl+V`) or drag-and-drop image files directly into any GitHub issue text box.
