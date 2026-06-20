import React, { useEffect, useRef, useCallback, useState } from 'react';
import * as PIXI from 'pixi.js';
import { useCameraStore } from '../store/camera';
import { useSimStore } from '../store/simulation';

const TILE_SIZE = 4; // pixels per tile at zoom=1

export default function WorldRenderer() {
  const canvasRef = useRef<HTMLDivElement>(null);
  const [app, setApp] = useState<PIXI.Application | null>(null);
  const terrainSpriteRef = useRef<PIXI.Sprite | null>(null);
  const agentLayerRef = useRef<PIXI.Container | null>(null);
  const settlementLayerRef = useRef<PIXI.Container | null>(null);
  const territoryLayerRef = useRef<PIXI.Container | null>(null);
  const terrainTextureRef = useRef<PIXI.Texture | null>(null);
  const isDragging = useRef(false);
  const lastMouse = useRef({ x: 0, y: 0 });

  const { x: camX, y: camY, zoom, pan, setZoom } = useCameraStore();
  const {
    tileData, agentPositions, settlements, worldWidth, worldHeight,
    overlayMode, setSelectedAgent, setSelectedSettlement
  } = useSimStore(s => ({
    tileData: s.tileData,
    agentPositions: s.agentPositions,
    settlements: s.settlements,
    worldWidth: s.worldWidth,
    worldHeight: s.worldHeight,
    overlayMode: s.overlayMode,
    setSelectedAgent: s.setSelectedAgent,
    setSelectedSettlement: s.setSelectedSettlement,
  }));

  // Initialize PixiJS
  useEffect(() => {
    let active = true;
    let appInstance: PIXI.Application | null = null;

    const handleResize = () => {
      if (appInstance) {
        appInstance.renderer.resize(window.innerWidth, window.innerHeight);
      }
    };

    const initPixi = async () => {
      const app = new PIXI.Application();
      await app.init({
        width: window.innerWidth,
        height: window.innerHeight,
        backgroundColor: 0x0a0e1a,
        antialias: false,
        resolution: window.devicePixelRatio || 1,
        autoDensity: true,
      });

      if (!active) {
        app.destroy(true);
        return;
      }

      appInstance = app;
      setApp(app);
      if (canvasRef.current) {
        canvasRef.current.appendChild(app.canvas);
      }

      // Terrain layer
      const terrainContainer = new PIXI.Container();
      app.stage.addChild(terrainContainer);

      // Agent layer
      const agentLayer = new PIXI.Container();
      agentLayer.label = 'agents';
      app.stage.addChild(agentLayer);
      agentLayerRef.current = agentLayer;

      // Settlement layer
      const settlementLayer = new PIXI.Container();
      settlementLayer.label = 'settlements';
      app.stage.addChild(settlementLayer);
      settlementLayerRef.current = settlementLayer;

      // Territory layer
      const territoryLayer = new PIXI.Container();
      territoryLayer.label = 'territories';
      app.stage.addChildAt(territoryLayer, 1); // just above terrain
      territoryLayerRef.current = territoryLayer;
    };

    initPixi();
    window.addEventListener('resize', handleResize);

    return () => {
      active = false;
      window.removeEventListener('resize', handleResize);
      if (appInstance) {
        appInstance.destroy(true);
        setApp(null);
      }
    };
  }, []);

  // Build terrain texture from tile data
  useEffect(() => {
    if (!tileData || !app) return;

    // Create RGBA pixel buffer from tile data (7 bytes per tile: r,g,b,biome,elev,temp,river)
    const pixelData = new Uint8Array(worldWidth * worldHeight * 4);
    const tileStride = 7;

    for (let i = 0; i < worldWidth * worldHeight; i++) {
      const base = i * tileStride;
      let r = tileData[base];
      let g = tileData[base + 1];
      let b = tileData[base + 2];
      const isRiver = tileData[base + 6];

      if (overlayMode === 'temperature') {
        const temp = tileData[base + 5]; // 0-255 normalized
        r = temp;
        g = Math.max(0, 255 - temp * 2);
        b = Math.max(0, 255 - temp);
      } else if (overlayMode === 'rainfall') {
        // Blue intensity = rainfall
        const rain = tileData[base + 4];
        r = Math.max(0, 100 - rain);
        g = Math.max(0, 150 - rain);
        b = Math.min(255, 100 + rain * 1.5);
      }

      if (isRiver && overlayMode === 'terrain') {
        r = 30; g = 100; b = 200;
      }

      pixelData[i * 4] = r;
      pixelData[i * 4 + 1] = g;
      pixelData[i * 4 + 2] = b;
      pixelData[i * 4 + 3] = 255;
    }

    // Create canvas and draw pixel data
    const canvas = document.createElement('canvas');
    canvas.width = worldWidth;
    canvas.height = worldHeight;
    const ctx = canvas.getContext('2d');
    if (ctx) {
      const imgData = ctx.createImageData(worldWidth, worldHeight);
      imgData.data.set(pixelData);
      ctx.putImageData(imgData, 0, 0);
    }

    // Create texture
    if (terrainTextureRef.current) {
      terrainTextureRef.current.destroy();
    }
    const texture = PIXI.Texture.from(canvas);
    texture.source.scaleMode = 'nearest'; // Set scaleMode to nearest for pixel art aesthetic
    terrainTextureRef.current = texture;

    if (terrainSpriteRef.current) {
      terrainSpriteRef.current.destroy();
    }
    const sprite = new PIXI.Sprite(texture);
    sprite.scale.set(TILE_SIZE);
    sprite.label = 'terrain';
    // Remove old terrain sprite and add new
    app.stage.children
      .filter((c: any) => c.label === 'terrain')
      .forEach((c: any) => app.stage.removeChild(c));
    app.stage.addChildAt(sprite, 0);
    terrainSpriteRef.current = sprite;

  }, [tileData, overlayMode, worldWidth, worldHeight, app]);

  // Update camera transform
  useEffect(() => {
    if (!app) return;
    const cx = window.innerWidth / 2 - camX * TILE_SIZE * zoom;
    const cy = window.innerHeight / 2 - camY * TILE_SIZE * zoom;
    app.stage.x = cx;
    app.stage.y = cy;
    app.stage.scale.set(zoom);
  }, [camX, camY, zoom, app]);

  // Update agent dots
  useEffect(() => {
    const layer = agentLayerRef.current;
    if (!layer || !agentPositions) return;

    layer.removeChildren();
    const stride = 5; // x,y,r,g,b
    const count = agentPositions.length / stride;

    // Use a graphics batch for performance
    const gfx = new PIXI.Graphics();
    for (let i = 0; i < count; i++) {
      const x = agentPositions[i * stride] * TILE_SIZE;
      const y = agentPositions[i * stride + 1] * TILE_SIZE;
      const r = Math.round(agentPositions[i * stride + 2] * 255);
      const g = Math.round(agentPositions[i * stride + 3] * 255);
      const b = Math.round(agentPositions[i * stride + 4] * 255);
      const color = (r << 16) | (g << 8) | b;
      gfx.circle(x, y, 1.2);
      gfx.fill({ color, alpha: 0.9 });
    }
    layer.addChild(gfx);
  }, [agentPositions]);

  // Update settlement markers
  useEffect(() => {
    const layer = settlementLayerRef.current;
    if (!layer) return;
    layer.removeChildren();

    for (const s of settlements) {
      const gfx = new PIXI.Graphics();
      const typeColors: Record<string, number> = {
        Camp: 0xffd700,
        Village: 0xff8c00,
        Town: 0xff4500,
        City: 0xff0000,
      };
      const color = typeColors[s.settlementType] ?? 0xffd700;
      const size = s.settlementType === 'City' ? 6 : s.settlementType === 'Town' ? 4 : 3;
      gfx.star(s.x * TILE_SIZE, s.y * TILE_SIZE, 5, size, size * 0.5);
      gfx.fill({ color, alpha: 0.9 });
      gfx.stroke({ color: 0xffffff, alpha: 0.5, width: 0.5 });
      layer.addChild(gfx);

      // Name label
      const label = new PIXI.Text({
        text: s.name,
        style: {
          fontFamily: 'Inter',
          fontSize: 8,
          fill: 0xffffff,
          stroke: { color: 0x000000, width: 1.5 },
        },
      });
      label.x = s.x * TILE_SIZE + 5;
      label.y = s.y * TILE_SIZE - 4;
      layer.addChild(label);
    }
  }, [settlements]);

  // Update territory overlay
  useEffect(() => {
    const layer = territoryLayerRef.current;
    if (!layer) return;
    layer.removeChildren();
    layer.visible = overlayMode === 'politics';
    if (!layer.visible) return;

    for (const s of settlements) {
      if (s.influence <= 0) continue;
      
      const gfx = new PIXI.Graphics();
      const typeColors: Record<string, number> = {
        Camp: 0xffd700,
        Village: 0xff8c00,
        Town: 0xff4500,
        City: 0xff0000,
      };
      const color = typeColors[s.settlementType] ?? 0xffd700;
      
      gfx.circle(s.x * TILE_SIZE, s.y * TILE_SIZE, s.influence * TILE_SIZE);
      gfx.fill({ color, alpha: 0.2 });
      gfx.stroke({ color, alpha: 0.8, width: 2 });
      layer.addChild(gfx);
    }
  }, [settlements, overlayMode]);

  // Mouse event handlers for pan/zoom/click
  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    isDragging.current = true;
    lastMouse.current = { x: e.clientX, y: e.clientY };
  }, []);

  const handleMouseMove = useCallback((e: React.MouseEvent) => {
    if (!isDragging.current) return;
    const dx = e.clientX - lastMouse.current.x;
    const dy = e.clientY - lastMouse.current.y;
    pan(-dx, -dy);
    lastMouse.current = { x: e.clientX, y: e.clientY };
  }, [pan]);

  const handleMouseUp = useCallback(() => {
    isDragging.current = false;
  }, []);

  const handleWheel = useCallback((e: React.WheelEvent) => {
    e.preventDefault();
    const delta = e.deltaY > 0 ? 0.85 : 1.15;
    setZoom(useCameraStore.getState().zoom * delta);
  }, [setZoom]);

  const handleClick = useCallback((e: React.MouseEvent) => {
    // Convert screen coords to world coords
    const stageX = app?.stage.x ?? 0;
    const stageY = app?.stage.y ?? 0;
    const z = useCameraStore.getState().zoom;
    const worldX = (e.clientX - stageX) / (TILE_SIZE * z);
    const worldY = (e.clientY - stageY) / (TILE_SIZE * z);

    // Find nearest settlement
    const simStore = useSimStore.getState();
    const stl = simStore.settlements;
    let nearestSettlementIdx = null;
    let nearestSettlementDist = Infinity;
    for (let i = 0; i < stl.length; i++) {
      const s = stl[i];
      const dist = Math.hypot(s.x - worldX, s.y - worldY);
      if (dist < nearestSettlementDist && dist < 4.0) {
        nearestSettlementDist = dist;
        nearestSettlementIdx = i;
      }
    }

    if (nearestSettlementIdx !== null) {
      setSelectedSettlement(nearestSettlementIdx);
      return;
    }

    // Find nearest agent
    const positions = simStore.agentPositions;
    if (!positions) return;
    const stride = 5;
    let nearestIdx = null;
    let nearestDist = Infinity;
    for (let i = 0; i < positions.length / stride; i++) {
      const ax = positions[i * stride];
      const ay = positions[i * stride + 1];
      const dist = Math.hypot(ax - worldX, ay - worldY);
      if (dist < nearestDist && dist < 3.0) {
        nearestDist = dist;
        nearestIdx = i;
      }
    }
    setSelectedAgent(nearestIdx);
  }, [setSelectedAgent, setSelectedSettlement, app]);

  return (
    <div
      ref={canvasRef}
      className="world-canvas"
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      onMouseLeave={handleMouseUp}
      onWheel={handleWheel}
      onClick={handleClick}
      style={{ cursor: isDragging.current ? 'grabbing' : 'grab' }}
    />
  );
}
