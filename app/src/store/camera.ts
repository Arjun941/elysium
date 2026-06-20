import { create } from 'zustand';

interface CameraState {
  x: number;
  y: number;
  zoom: number;
  setCamera: (x: number, y: number, zoom: number) => void;
  pan: (dx: number, dy: number) => void;
  setZoom: (zoom: number) => void;
}

export const useCameraStore = create<CameraState>((set) => ({
  x: 128,
  y: 128,
  zoom: 2.0,
  setCamera: (x, y, zoom) => set({ x, y, zoom }),
  pan: (dx, dy) => set(s => ({ x: s.x + dx / s.zoom, y: s.y + dy / s.zoom })),
  setZoom: (zoom) => set({ zoom: Math.max(0.5, Math.min(20, zoom)) }),
}));

if (typeof window !== 'undefined') {
  (window as any).useCameraStore = useCameraStore;
}
