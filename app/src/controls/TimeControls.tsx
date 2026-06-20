import React from 'react';
import { useSimStore } from '../store/simulation';
import { useShallow } from 'zustand/react/shallow';

const SPEED_OPTIONS = [
  { label: '⏸', value: 0, title: 'Pause' },
  { label: '▶', value: 1, title: '1× Speed' },
  { label: '▶▶', value: 2, title: '2× Speed' },
  { label: '▶▶▶', value: 5, title: '5× Speed' },
  { label: '⚡', value: 10, title: '10× Speed' },
];

export default function TimeControls() {
  const { tick, speed, setSpeed, agentCount, settlementCount } = useSimStore(
    useShallow(s => ({
      tick: s.tick,
      speed: s.speed,
      setSpeed: s.setSpeed,
      agentCount: s.agentCount,
      settlementCount: s.settlementCount,
    }))
  );

  const year = Math.floor(tick / (365 * 24)) + 1;
  const dayOfYear = Math.floor((tick % (365 * 24)) / 24) + 1;
  const seasonNames = ['Spring', 'Summer', 'Autumn', 'Winter'];
  const seasonIdx = Math.floor(((dayOfYear - 1) / 365) * 4) % 4;
  const season = seasonNames[seasonIdx];

  return (
    <div className="time-controls glass-panel">
      <div className="time-info">
        <div className="time-main">
          <span className="year-label">Year {year}</span>
          <span className="season-label">{season}</span>
          <span className="day-label">Day {dayOfYear}</span>
        </div>
        <div className="time-stats">
          <span className="stat-item">👥 {agentCount.toLocaleString()}</span>
          <span className="stat-item">🏘 {settlementCount}</span>
        </div>
      </div>
      <div className="speed-controls">
        {SPEED_OPTIONS.map(opt => (
          <button
            key={opt.value}
            id={`speed-${opt.value}`}
            className={`speed-btn ${speed === opt.value ? 'active' : ''}`}
            onClick={() => setSpeed(opt.value)}
            title={opt.title}
          >
            {opt.label}
          </button>
        ))}
      </div>
    </div>
  );
}
