import React, { useEffect, useState } from 'react';
import { Copy, Minus, Plus, Square, X } from 'lucide-react';
import { isTauriDesktop } from '../protocol/desktopHid';
import { GaussMark } from './AboutPanel';
import { Tooltip } from './Tooltip';
import type { useDesktopZoom } from '../hooks/useDesktopZoom';

interface DesktopTitlebarProps {
  zoom: ReturnType<typeof useDesktopZoom>;
  subtitle?: string | null;
  connected?: boolean;
  isSimulator?: boolean;
}

export const DesktopTitlebar: React.FC<DesktopTitlebarProps> = ({
  zoom,
  subtitle,
  connected = false,
  isSimulator = false,
}) => {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    if (!isTauriDesktop()) return;
    let active = true;
    let unlisten: (() => void) | null = null;

    void (async () => {
      try {
        const { getCurrentWindow } = await import('@tauri-apps/api/window');
        const win = getCurrentWindow();
        const initial = await win.isMaximized();
        if (active) setMaximized(initial);
        unlisten = await win.onResized(async () => {
          const m = await win.isMaximized();
          if (active) setMaximized(m);
        });
      } catch {
        // ignore
      }
    })();

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  if (!isTauriDesktop()) return null;

  const handleMinimize = async () => {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await getCurrentWindow().minimize();
  };

  const handleToggleMaximize = async () => {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    const win = getCurrentWindow();
    await win.toggleMaximize();
    setMaximized(await win.isMaximized());
  };

  const handleClose = async () => {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await getCurrentWindow().close();
  };

  return (
    <header
      data-tauri-drag-region
      onDoubleClick={() => void handleToggleMaximize()}
      className="flex h-[34px] shrink-0 select-none items-center justify-between border-b border-zinc-800/80 bg-[#07090e] pl-3"
    >
      {/* Left: Brand + Live Connection Indicator */}
      <div data-tauri-drag-region className="flex min-w-0 items-center gap-2">
        <GaussMark className="h-4 w-4 text-amber-400" />
        <span data-tauri-drag-region className="text-[11.5px] font-bold tracking-tight text-zinc-200">
          Gauss
        </span>
        {connected && subtitle && (
          <span
            data-tauri-drag-region
            className="inline-flex min-w-0 items-center gap-1.5 rounded-full border border-zinc-800/90 bg-zinc-900/80 px-2 py-0.5 font-mono text-[10px] text-zinc-400"
          >
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                isSimulator ? 'bg-sky-400' : 'bg-emerald-400'
              }`}
            />
            <span data-tauri-drag-region className="truncate">{subtitle}</span>
          </span>
        )}
      </div>

      {/* Center Drag Fill */}
      <div data-tauri-drag-region className="h-full flex-1" />

      {!zoom.failed && (
        <div
          role="group"
          aria-label="Interface zoom"
          onDoubleClick={(event) => event.stopPropagation()}
          className="mr-2 flex shrink-0 items-center rounded-md border border-zinc-800 bg-zinc-950 text-zinc-300 [&_button]:h-6 [&_button]:rounded [&_button]:hover:bg-zinc-800 [&_button]:disabled:opacity-35"
        >
          <button type="button" className="grid w-7 place-items-center" title="Zoom out (Ctrl −)"
            aria-label="Zoom out" disabled={!zoom.canShrink} onClick={() => zoom.adjust(-1)}>
            <Minus className="h-3.5 w-3.5" />
          </button>
          <button type="button" className="w-12 text-xs font-medium tabular-nums" title="Reset zoom (Ctrl 0)"
            aria-label={`Reset zoom, currently ${zoom.percent}%`} onClick={() => zoom.adjust(0)}>
            {zoom.percent}%
          </button>
          <button type="button" className="grid w-7 place-items-center" title="Zoom in (Ctrl +)"
            aria-label="Zoom in" disabled={!zoom.canGrow} onClick={() => zoom.adjust(1)}>
            <Plus className="h-3.5 w-3.5" />
          </button>
        </div>
      )}

      {/* Right: Custom Native Window Controls */}
      <div className="flex h-full items-stretch">
        <Tooltip content="Minimize" side="bottom" className="flex h-full">
          <button
            type="button"
            onClick={() => void handleMinimize()}
            aria-label="Minimize"
            className="flex w-11 items-center justify-center text-zinc-400 transition-colors hover:bg-zinc-800/80 hover:text-zinc-100"
          >
            <Minus className="h-3.5 w-3.5" />
          </button>
        </Tooltip>
        <Tooltip content={maximized ? 'Restore' : 'Maximize'} side="bottom" className="flex h-full">
          <button
            type="button"
            onClick={() => void handleToggleMaximize()}
            aria-label={maximized ? 'Restore' : 'Maximize'}
            className="flex w-11 items-center justify-center text-zinc-400 transition-colors hover:bg-zinc-800/80 hover:text-zinc-100"
          >
            {maximized ? (
              <Copy className="h-3 w-3 -scale-x-100" />
            ) : (
              <Square className="h-3 w-3" />
            )}
          </button>
        </Tooltip>
        <Tooltip content="Close" side="bottom" className="flex h-full">
          <button
            type="button"
            onClick={() => void handleClose()}
            aria-label="Close"
            className="flex w-11 items-center justify-center text-zinc-400 transition-colors hover:bg-red-500/85 hover:text-white"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </Tooltip>
      </div>
    </header>
  );
};
