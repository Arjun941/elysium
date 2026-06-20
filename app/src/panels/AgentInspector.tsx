import React from 'react';
import { useSimStore } from '../store/simulation';
import { useShallow } from 'zustand/react/shallow';

function NeedBar({ label, value, color }: { label: string; value: number; color: string }) {
  const pct = Math.round(value * 100);
  const urgency = value > 0.7 ? 'critical' : value > 0.4 ? 'warning' : 'fine';
  return (
    <div className="need-row">
      <span className="need-label">{label}</span>
      <div className="need-bar-bg">
        <div
          className={`need-bar-fill need-${urgency}`}
          style={{ width: `${pct}%`, background: color }}
        />
      </div>
      <span className="need-value">{pct}%</span>
    </div>
  );
}

export default function AgentInspector() {
  const { selectedAgentInfo, setSelectedAgent } = useSimStore(
    useShallow(s => ({
      selectedAgentInfo: s.selectedAgentInfo,
      setSelectedAgent: s.setSelectedAgent,
    }))
  );

  if (!selectedAgentInfo) return null;
  const a = selectedAgentInfo;

  return (
    <div className="inspector glass-panel" id="agent-inspector">
      <div className="inspector-header">
        <div className="inspector-title-row">
          <h2 className="inspector-name">{a.name}</h2>
          <button className="inspector-close" onClick={() => setSelectedAgent(null)}>✕</button>
        </div>
        <div className="inspector-subtitle">
          {a.sex} · Age {a.age.toFixed(1)} · {a.occupation}
        </div>
        <div className="inspector-coords">
          📍 ({a.x.toFixed(1)}, {a.y.toFixed(1)})
        </div>
      </div>

      <div className="inspector-section">
        <div className="section-title">Current Action</div>
        <div className="action-display">
          <span className="action-name">{a.currentAction ? a.currentAction.replace(/([A-Z])/g, ' $1').trim() : 'Unknown'}</span>
          <span className="action-reason">{a.actionReason}</span>
        </div>
      </div>

      <div className="inspector-section">
        <div className="section-title">Culture & Tech</div>
        <div className="culture-display">
          <span><strong>Culture:</strong> {a.cultureId}</span>
          <div className="tech-list" style={{ marginTop: '0.5rem', fontSize: '0.8rem', color: '#a0a0a0' }}>
            <strong>Known Tech:</strong> {a.knownTechnologies?.join(', ') || 'None'}
          </div>
        </div>
      </div>

      <div className="inspector-section">
        <div className="section-title">Needs</div>
        <NeedBar label="Hunger" value={a.hunger} color="#e8693a" />
        <NeedBar label="Thirst" value={a.thirst} color="#3a8be8" />
        <NeedBar label="Sleep" value={a.sleep} color="#8b5cf6" />
        <NeedBar label="Social" value={a.social} color="#ec4899" />
        <NeedBar label="Safety" value={a.safety} color="#f59e0b" />
        <NeedBar label="Shelter" value={a.shelter} color="#6b7280" />
        <NeedBar label="Curiosity" value={a.curiosity} color="#10b981" />
        <NeedBar label="Happiness" value={a.happiness} color="#f43f5e" />
      </div>

      <div className="inspector-section">
        <div className="section-title">Vitals</div>
        <NeedBar label="Health" value={1 - a.health} color="#22c55e" />
        <NeedBar label="Energy" value={1 - a.energy} color="#fbbf24" />
      </div>

      {a.relationships && a.relationships.length > 0 && (
        <div className="inspector-section">
          <div className="section-title">Relationships</div>
          <div className="relationships-list">
            {a.relationships.map((r, i) => (
              <div key={i} className="relationship-item">
                <span className="rel-type">{r.rel_type}</span>
                <span className="rel-target">with Agent #{r.target_id}</span>
                <span className="rel-stats">❤️ {(r.love * 100).toFixed(0)}%</span>
              </div>
            ))}
          </div>
        </div>
      )}

      {a.recentMemories && a.recentMemories.length > 0 && (
        <div className="inspector-section">
          <div className="section-title">Memories</div>
          <div className="memories-list">
            {a.recentMemories.map((m, i) => (
              <div key={i} className="memory-item">
                <span className="mem-type">{m.memory_type}</span>
                <span className="mem-tick">Tick {m.tick}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
