import React from 'react';
import { useSimStore } from '../store/simulation';
import { useShallow } from 'zustand/react/shallow';

export default function SettlementInspector() {
  const { selectedSettlementIndex, settlements, setSelectedSettlement } = useSimStore(
    useShallow(s => ({
      selectedSettlementIndex: s.selectedSettlementIndex,
      settlements: s.settlements,
      setSelectedSettlement: s.setSelectedSettlement,
    }))
  );

  if (selectedSettlementIndex === null) return null;
  const s = settlements[selectedSettlementIndex];
  if (!s) return null;

  return (
    <div className="inspector glass-panel" id="settlement-inspector" style={{ right: 20, left: 'auto' }}>
      <div className="inspector-header">
        <div className="inspector-title-row">
          <h2 className="inspector-name">{s.name}</h2>
          <button className="inspector-close" onClick={() => setSelectedSettlement(null)}>✕</button>
        </div>
        <div className="inspector-subtitle">
          {s.settlementType} · Population: {s.population}
        </div>
        <div className="inspector-coords">
          📍 ({s.x.toFixed(1)}, {s.y.toFixed(1)}) · Wealth: {s.wealth.toFixed(2)} 🪙
        </div>
      </div>

      <div className="inspector-section">
        <div className="section-title">Market Prices</div>
        <div className="market-prices">
          {Object.entries(s.marketPrices || {}).map(([res, price], idx) => (
            <div key={idx} className="price-row" style={{ display: 'flex', justifyContent: 'space-between', margin: '4px 0' }}>
              <span className="price-label">{res}</span>
              <span className="price-value" style={{ fontFamily: 'monospace' }}>{price.toFixed(2)} 🪙</span>
            </div>
          ))}
        </div>
      </div>

      {(s.leaderName || s.influence > 0) && (
        <div className="inspector-section">
          <div className="section-title">Politics</div>
          <div className="politics-info">
            <div style={{ margin: '4px 0' }}><strong>Leader:</strong> {s.leaderName || 'None'}</div>
            <div style={{ margin: '4px 0' }}><strong>Influence:</strong> {s.influence.toFixed(1)} km</div>
          </div>
        </div>
      )}
    </div>
  );
}
