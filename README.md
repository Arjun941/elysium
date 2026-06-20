# 🌍 Elysium

Welcome to **Elysium**, a high-performance, emergent civilization simulator where tiny agents try their best to survive, forage, and build societies, all while you watch from above (and occasionally play God).

The simulation runs a custom Entity Component System (ECS) engine written in **Rust**, compiled to **WebAssembly**, and rendered in real-time on a GPU-accelerated canvas via **PixiJS v8** and **React**.

![Elysium Screenshot](screenshot.png)

---

## ✨ Features

- **High-Performance Rust Backend:** Uses the lightweight `hecs` ECS library to simulate hundreds of agents concurrently without breaking a sweat.
- **Procedural World Generation:** Generates islands using OpenSimplex noise and runs simplified **hydraulic erosion** to carve out natural-looking terrain and river networks.
- **Emergent Agent Behavior:** 400 agents spawned across 40 different tribe camps make decisions based on utility-based AI. They:
  - Seek food and fresh water when their needs decay.
  - Stash food in camps.
  - Seek shelter or stay warm when cold.
  - Reproduce under realistic demographic constraints (like pregnancy periods and age limits).
- **Smooth GPU Rendering:** Powered by **PixiJS v8**, featuring smooth panning, zooming, and dynamic visual indicators for agent statuses (green 🟢, yellow 🟡, and red 🔴 need urgency rings).
- **God Mode (WIP):** Allows you to intervene directly in the world—smite agents, bless them with extra health, spawn resources, or trigger natural disasters.
- **Timeline & Event History:** Records major events like births, deaths, and structural transitions, giving you a full historical log of your pocket universe.

---

## 🛠️ Tech Stack

- **Simulation Core (Rust):** compiled to WebAssembly via `wasm-pack` and `wasm-bindgen`.
- **Frontend (TypeScript):** React 18 for the UI/panels, PixiJS v8 for canvas rendering, and Zustand for state management.
- **Build Tools:** Vite with top-level await and WASM integration plugins.

---

## 🚀 Getting Started

### Prerequisites
Make sure you have the following installed:
- [Node.js](https://nodejs.org/) (v18+ recommended)
- [Rust & Cargo](https://rustup.rs/)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) (for building the Rust WASM package)

### Installation & Running
1. Clone this repository (or navigate to the directory).
2. Install dependencies and start the development server by running:
   ```bash
   npm run dev
   ```
   *This command will automatically compile the Rust simulation to WebAssembly, install frontend packages, and spin up the Vite development server.*
3. Open `http://localhost:5173` in your browser to watch the simulation run!

---

## 🕹️ Controls
- **Left Click & Drag:** Pan the map.
- **Mouse Wheel:** Zoom in and out.
- **Click on Agent / Tile:** View detailed information in the Inspector Panel.
