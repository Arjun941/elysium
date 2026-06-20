import * as Comlink from 'comlink';
// @ts-ignore
import initWasm, { Simulation } from '../../../sim/pkg/elysium_sim.js';
// @ts-ignore
import wasmUrl from '../../../sim/pkg/elysium_sim_bg.wasm?url';

let sim: any = null;

export interface RenderFrame {
  tick: number;
  agentPositions: ArrayBuffer;
  agentCount: number;
  settlements: any[];
  events: any[];
}

export interface SimWorkerAPI {
  init(seed: number, width: number, height: number): Promise<void>;
  step(steps?: number): Promise<number>;
  stepAndGetFrame(steps?: number): Promise<RenderFrame>;
  getTileData(): Promise<ArrayBuffer>;
  getAgentInfo(index: number): Promise<unknown>;
  getTileInfo(x: number, y: number): Promise<unknown>;
  getAgentCount(): Promise<number>;
  getSettlements(): Promise<unknown>;
  getEvents(count: number): Promise<unknown>;
  setSpeed(speed: number): Promise<void>;
}

const api: SimWorkerAPI = {
  async init(seed, width, height) {
    try {
      await initWasm(wasmUrl);
      sim = new Simulation(seed, width, height);
      console.log('[SimWorker] Simulation initialized:', width, 'x', height);
    } catch (e) {
      console.error('[SimWorker] Failed to load WASM:', e);
      throw e;
    }
  },

  async step(steps = 1) {
    if (!sim) throw new Error('Not initialized');
    for (let i = 0; i < steps; i++) {
      sim.tick();
    }
    return sim.get_tick();
  },

  async stepAndGetFrame(steps = 1) {
    if (!sim) return null as any;
    for (let i = 0; i < steps; i++) {
      sim.tick();
    }
    const positions: Float32Array = sim.get_agent_positions();
    const settlements = sim.get_settlements();
    const events = sim.get_recent_events(20);
    
    return {
      tick: Number(sim.get_tick()),
      agentPositions: positions.slice().buffer,
      agentCount: sim.get_agent_count(),
      settlements: settlements ?? [],
      events: events ?? [],
    } as RenderFrame;
  },

  async getTileData() {
    if (!sim) throw new Error('Not initialized');
    const data: Uint8Array = sim.get_tile_data();
    return data.slice().buffer as ArrayBuffer;
  },

  async getAgentInfo(index) {
    if (!sim) return null;
    return sim.get_agent_info(index);
  },

  async getTileInfo(x, y) {
    if (!sim) return null;
    return sim.get_tile_info(x, y);
  },

  async getAgentCount() {
    return sim?.get_agent_count() ?? 0;
  },

  async getSettlements() {
    return sim?.get_settlements() ?? [];
  },

  async getEvents(count) {
    return sim?.get_recent_events(count) ?? [];
  },

  async setSpeed(_speed) {
    // Speed is managed by the render loop in simulation.ts
  },
};

Comlink.expose(api);
