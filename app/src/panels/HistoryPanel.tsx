import React, { useState } from 'react';
import { useSimStore } from '../store/simulation';

const EVENT_ICONS: Record<string, string> = {
  agentDeath: '💀',
  agentBirth: '🌱',
  settlementFounded: '🏕️',
  settlementGrown: '🏘️',
  resourceDepleted: '⚠️',
  climateEvent: '🌦️',
  populationMilestone: '👥',
};

export default function HistoryPanel() {
  const [open, setOpen] = useState(false);
  const recentEvents = useSimStore(s => s.recentEvents);

  return (
    <div className={`history-panel glass-panel ${open ? 'open' : ''}`} id="history-panel">
      <div className="history-header" onClick={() => setOpen(v => !v)}>
        <span className="history-title">📜 History</span>
        <span className="history-toggle">{open ? '▲' : '▼'}</span>
      </div>
      {open && (
        <div className="history-list">
          {recentEvents.length === 0 && (
            <div className="history-empty">History is being written...</div>
          )}
          {recentEvents.map((ev, i) => (
            <div key={i} className="history-event">
              <span className="event-icon">{EVENT_ICONS[ev.eventType] ?? '📝'}</span>
              <div className="event-content">
                <span className="event-desc">{ev.description}</span>
                <span className="event-tick">Tick {ev.tick}</span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
