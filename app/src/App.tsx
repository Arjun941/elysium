import React, { useEffect, useRef, useState } from 'react';
import { SimProvider, useSimStore } from './store/simulation';
import WorldRenderer from './renderer/WorldRenderer';
import TimeControls from './controls/TimeControls';
import AgentInspector from './panels/AgentInspector';
import SettlementInspector from './panels/SettlementInspector';
import HistoryPanel from './panels/HistoryPanel';
import MapOverlayControls from './controls/MapOverlayControls';
import StatsBar from './panels/StatsBar';
import LoadingScreen from './panels/LoadingScreen';

function SimulationView() {
  const initialized = useSimStore(s => s.initialized);

  if (!initialized) {
    return <LoadingScreen />;
  }

  return (
    <div className="app">
      <WorldRenderer />
      <StatsBar />
      <TimeControls />
      <MapOverlayControls />
      <AgentInspector />
      <SettlementInspector />
      <HistoryPanel />
    </div>
  );
}

export default function App() {
  return (
    <SimProvider>
      <SimulationView />
    </SimProvider>
  );
}
