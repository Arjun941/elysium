import React from 'react';
import { useSimStore } from '../store/simulation';
import { useShallow } from 'zustand/react/shallow';
import { useCameraStore } from '../store/camera';

export default function StatsBar() {
  const { tick, agentCount, settlementCount } = useSimStore(
    useShallow(s => ({ tick: s.tick, agentCount: s.agentCount, settlementCount: s.settlementCount }))
  );
  const zoom = useCameraStore(s => s.zoom);

  return (
    <div className="stats-bar">
      <span className="stats-item">Elysium</span>
      <span className="stats-divider">·</span>
      <span className="stats-item">Tick {tick.toLocaleString()}</span>
      <span className="stats-divider">·</span>
      <span className="stats-item">{agentCount} agents</span>
      <span className="stats-divider">·</span>
      <span className="stats-item">{settlementCount} settlements</span>
      <span className="stats-divider">·</span>
      <span className="stats-item">{zoom.toFixed(1)}× zoom</span>
    </div>
  );
}
