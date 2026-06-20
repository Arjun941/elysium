import React, { useEffect, useState } from 'react';

const STEPS = [
  'Sculpting the earth...',
  'Carving rivers and valleys...',
  'Seeding resources...',
  'Sculpting mountains...',
  'Simulating climate...',
  'Awakening the first humans...',
  'The world stirs to life...',
];

export default function LoadingScreen() {
  const [stepIdx, setStepIdx] = useState(0);

  useEffect(() => {
    const interval = setInterval(() => {
      setStepIdx(i => Math.min(i + 1, STEPS.length - 1));
    }, 600);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="loading-screen">
      <div className="loading-content">
        <div className="loading-logo">
          <div className="logo-glyph">⟁</div>
          <h1 className="logo-title">ELYSIUM</h1>
          <p className="logo-subtitle">Emergent Civilization Simulator</p>
        </div>
        <div className="loading-progress">
          <div className="progress-bar">
            <div
              className="progress-fill"
              style={{ width: `${((stepIdx + 1) / STEPS.length) * 100}%` }}
            />
          </div>
          <p className="loading-step">{STEPS[stepIdx]}</p>
        </div>
        <div className="loading-footer">
          Every war, religion, and trade route emerges naturally.
        </div>
      </div>
    </div>
  );
}
