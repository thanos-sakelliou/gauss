import { useCallback, useEffect, useState } from 'react';
import { isTauriDesktop } from '../protocol/desktopHid';

const levels = [80, 90, 100, 110, 125, 140, 150, 175, 200];
const key = 'gauss-desktop-zoom';

function savedZoom() {
  try {
    const value = Number(localStorage.getItem(key));
    if (levels.includes(value)) return value;
  } catch {
    // The controls still work if storage is unavailable.
  }
  return 100;
}

export function useDesktopZoom() {
  const [percent, setPercent] = useState(savedZoom);
  const [failed, setFailed] = useState(false);

  const adjust = useCallback((step: -1 | 0 | 1) => {
    setPercent((current) => step === 0 ? 100 : levels[levels.indexOf(current) + step] ?? current);
  }, []);

  useEffect(() => {
    if (!isTauriDesktop()) return;
    let active = true;
    void (async () => {
      try {
        const { getCurrentWebview } = await import('@tauri-apps/api/webview');
        if (!active) return;
        await getCurrentWebview().setZoom(percent / 100);
      } catch {
        if (active) setFailed(true);
        return;
      }
      if (!active) return;
      try {
        localStorage.setItem(key, String(percent));
      } catch {
        // Keep this window's zoom even if it cannot be saved.
      }
    })();
    return () => { active = false; };
  }, [percent]);

  return { percent, adjust, failed, canShrink: percent > levels[0], canGrow: percent < levels[levels.length - 1] };
}
