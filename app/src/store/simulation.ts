import { create } from 'zustand';
import { useShallow } from 'zustand/react/shallow';
import React, { createContext, useContext, useEffect, useRef } from 'react';
import * as Comlink from 'comlink';
import type { SimWorkerAPI } from '../workers/sim.worker';

export type OverlayMode = 'terrain' | 'temperature' | 'rainfall' | 'resources' | 'population' | 'politics';

interface SimState {
  initialized: boolean;
  tick: number;
  speed: number; // 0 = paused, 1/2/5/10
  agentCount: number;
  settlementCount: number;
  tileData: Uint8Array | null;       // tile RGBA data from WASM
  agentPositions: Float32Array | null; // [x,y,r,g,b,...] per agent
  settlements: SettlementInfo[];
  recentEvents: HistoricalEvent[];
  overlayMode: OverlayMode;
  selectedAgentIndex: number | null;
  selectedAgentInfo: AgentInfo | null;
  selectedSettlementIndex: number | null;
  worldWidth: number;
  worldHeight: number;
  worker: Comlink.Remote<SimWorkerAPI> | null;

  // Actions
  setWorker: (w: Comlink.Remote<SimWorkerAPI>) => void;
  setInitialized: (v: boolean, w: number, h: number) => void;
  setTick: (tick: number) => void;
  setAgentCount: (n: number) => void;
  setSpeed: (s: number) => void;
  setOverlayMode: (m: OverlayMode) => void;
  setSelectedAgent: (idx: number | null) => void;
  setSelectedSettlement: (idx: number | null) => void;
  updateRenderFrame: (data: {
    tick: number;
    agentPositions: Float32Array;
    settlements: SettlementInfo[];
    events: HistoricalEvent[];
    agentCount: number;
  }) => void;
  setSelectedAgentInfo: (info: AgentInfo | null) => void;
  setTileData: (data: Uint8Array) => void;
}

export interface AgentInfo {
  name: string;
  age: number;
  sex: string;
  occupation: string;
  health: number;
  hunger: number;
  thirst: number;
  sleep: number;
  energy: number;
  happiness: number;
  social: number;
  safety: number;
  shelter: number;
  curiosity: number;
  x: number;
  y: number;
  currentAction: string;
  actionReason: string;
  relationships: any[];
  recentMemories: any[];
  cultureId: string;
  knownTechnologies: string[];
}

export interface SettlementInfo {
  x: number;
  y: number;
  name: string;
  population: number;
  settlementType: string;
  wealth: number;
  marketPrices: Record<string, number>;
  leaderName?: string;
  influence: number;
}

export interface HistoricalEvent {
  tick: number;
  eventType: string;
  description: string;
  x: number;
  y: number;
}

export const useSimStore = create<SimState>((set, get) => ({
  initialized: false,
  tick: 0,
  speed: 1,
  agentCount: 0,
  settlementCount: 0,
  tileData: null,
  agentPositions: null,
  settlements: [],
  recentEvents: [],
  overlayMode: 'terrain',
  selectedAgentIndex: null,
  selectedAgentInfo: null,
  selectedSettlementIndex: null,
  worldWidth: 256,
  worldHeight: 256,
  worker: null,

  setWorker: (w) => set({ worker: w }),
  setInitialized: (v, w, h) => set({ initialized: v, worldWidth: w, worldHeight: h }),
  setTick: (tick) => set({ tick }),
  setAgentCount: (agentCount) => set({ agentCount }),
  setSpeed: (speed) => set({ speed }),
  setOverlayMode: (overlayMode) => set({ overlayMode }),
  setSelectedAgent: (idx) => {
    set({ selectedAgentIndex: idx, selectedAgentInfo: null });
    if (idx !== null) {
      const w = get().worker;
      if (w) {
        w.getAgentInfo(idx).then(info => {
          set({ selectedAgentInfo: info as AgentInfo });
        });
      }
    }
  },
  setSelectedSettlement: (idx) => set({ selectedSettlementIndex: idx, selectedAgentIndex: null }),
  updateRenderFrame: (data) => set({
    tick: data.tick,
    agentPositions: data.agentPositions,
    settlements: data.settlements,
    recentEvents: data.events,
    agentCount: data.agentCount,
    settlementCount: data.settlements.length,
  }),
  setSelectedAgentInfo: (info) => set({ selectedAgentInfo: info }),
  setTileData: (data) => set({ tileData: data }),
}));

if (typeof window !== 'undefined') {
  (window as any).useSimStore = useSimStore;
}

// Provider that initializes the simulation worker
export function SimProvider({ children }: { children: React.ReactNode }) {
  const { setWorker, setInitialized, setTileData, updateRenderFrame, speed, setSelectedAgentInfo, selectedAgentIndex } = useSimStore(
    useShallow(s => ({
      setWorker: s.setWorker,
      setInitialized: s.setInitialized,
      setTileData: s.setTileData,
      updateRenderFrame: s.updateRenderFrame,
      speed: s.speed,
      setSelectedAgentInfo: s.setSelectedAgentInfo,
      selectedAgentIndex: s.selectedAgentIndex,
    }))
  );

  const workerRef = useRef<Comlink.Remote<SimWorkerAPI> | null>(null);
  const loopRef = useRef<number | null>(null);
  const speedRef = useRef(speed);
  speedRef.current = speed;

  useEffect(() => {
    const rawWorker = new Worker(new URL('../workers/sim.worker.ts', import.meta.url), { type: 'module' });
    const worker = Comlink.wrap<SimWorkerAPI>(rawWorker);
    workerRef.current = worker;
    setWorker(worker);

    (async () => {
      await worker.init(42, 256, 256);
      const tileData = await worker.getTileData();
      setTileData(new Uint8Array(tileData));
      setInitialized(true, 256, 256);

      // Start render loop
      let lastTime = 0;
      const TICK_INTERVAL_MS = 50; // ~20 ticks/sec at 1x

      function renderLoop(time: number) {
        loopRef.current = requestAnimationFrame(renderLoop);
        const elapsed = time - lastTime;

        const currentSpeed = speedRef.current;
        if (currentSpeed === 0 || elapsed < TICK_INTERVAL_MS / Math.max(currentSpeed, 0.1)) {
          return;
        }
        lastTime = time;

        // Fire and forget - don't await in rAF
        worker.stepAndGetFrame(currentSpeed).then(frame => {
          if (frame) {
            updateRenderFrame({
              tick: frame.tick,
              agentPositions: new Float32Array(frame.agentPositions),
              settlements: frame.settlements,
              events: frame.events,
              agentCount: frame.agentCount,
            });
          }
        });
      }

      loopRef.current = requestAnimationFrame(renderLoop);
    })();

    return () => {
      if (loopRef.current) cancelAnimationFrame(loopRef.current);
      rawWorker.terminate();
    };
  }, []);

  // Refresh selected agent info periodically
  useEffect(() => {
    if (selectedAgentIndex === null || !workerRef.current) return;
    const interval = setInterval(async () => {
      const info = await workerRef.current!.getAgentInfo(selectedAgentIndex);
      setSelectedAgentInfo(info as AgentInfo);
    }, 500);
    return () => clearInterval(interval);
  }, [selectedAgentIndex]);

  return React.createElement(React.Fragment, null, children);
}
