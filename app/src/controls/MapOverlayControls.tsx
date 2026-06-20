import React from 'react';
import { useSimStore, OverlayMode } from '../store/simulation';

const OVERLAYS: { mode: OverlayMode; label: string; icon: string }[] = [
  { mode: 'terrain', label: 'Terrain', icon: '🌍' },
  { mode: 'temperature', label: 'Temperature', icon: '🌡️' },
  { mode: 'rainfall', label: 'Rainfall', icon: '🌧️' },
  { mode: 'resources', label: 'Resources', icon: '⛏️' },
  { mode: 'population', label: 'Population', icon: '👥' },
  { mode: 'politics', label: 'Politics', icon: '👑' },
];

export default function MapOverlayControls() {
  const { overlayMode, setOverlayMode } = useSimStore(s => ({
    overlayMode: s.overlayMode,
    setOverlayMode: s.setOverlayMode,
  }));

  return (
    <div className="overlay-controls glass-panel">
      <div className="overlay-title">Map View</div>
      {OVERLAYS.map(o => (
        <button
          key={o.mode}
          id={`overlay-${o.mode}`}
          className={`overlay-btn ${overlayMode === o.mode ? 'active' : ''}`}
          onClick={() => setOverlayMode(o.mode)}
          title={o.label}
        >
          <span className="overlay-icon">{o.icon}</span>
          <span className="overlay-label">{o.label}</span>
        </button>
      ))}
    </div>
  );
}
