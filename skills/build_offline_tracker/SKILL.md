---
name: build_offline_system_tracker
description: Instructions for building an offline-first system activity tracker with Rust, Tauri, and React.
---

# Build Offline System Activity Tracker

This skill guides the creation of a privacy-focused, offline system tracker that records software activity and hardware usage.

## Architecture

1.  **Background Worker (Daemon)**
    *   **Technology**: Rust (using `sysinfo`, `windows` crate, `nvml-wrapper`).
    *   **Role**: Starts with the system, runs silently.
    *   **Tasks**:
        *   Polls process list (CPU, RAM) every second.
        *   Tracks active foreground window title/app.
        *   Monitors GPU/CPU power (Watts) and temperature.
        *   Writes all data to a local SQLite database (`.db` file).

2.  **Data Storage (The Log)**
    *   **Technology**: SQLite (via `rusqlite`).
    *   **Schema**:
        *   `process_metrics`: Timestamped snapshots of process resource usage.
        *   `system_metrics`: Global CPU/RAM/GPU stats.
        *   `active_window`: Timeline of what user is focusing on.
        *   `sessions`: Boot and shutdown references.
    *   **Privacy**: File stored in `%LOCALAPPDATA%`, never uploaded.

3.  **GUI (Tauri)**
    *   **Technology**: Tauri v2, React, TypeScript, TailwindCSS.
    *   **Role**: Visualization client.
    *   **Design**: "SystemPulse" aesthetic (Dark mode, Emerald/Blue accents, Glassmorphism).
    *   **Design Reference**: Follow UI patterns from [Joseph-VJ/sys](https://github.com/Joseph-VJ/sys)
    *   **Data Source**: Reads purely from the SQLite database populated by the Daemon.

## Implementation Checklist

### 1. Daemon Implementation
- [ ] Initialize `sysinfo` System object.
- [ ] Implement `WindowTracker` for Win32 API interactions.
- [ ] Set up `nvml-wrapper` for NVIDIA GPU stats (handle missing drivers gracefully).
- [ ] Create SQLite schema with WAL mode for concurrent access.
- [ ] Run main loop: Collect -> Insert -> Sleep(1s).

### 2. Frontend Design (SystemPulse)
- [ ] Install dependencies: `lucide-react`, `recharts`, `tailwindcss`, `clsx`, `tailwind-merge`.
- [ ] **Design Reference**: Implement components following the patterns in [Joseph-VJ/sys](https://github.com/Joseph-VJ/sys)
- [ ] Components:
    *   `Sidebar`: Navigation (Overview, Processes, Timeline, History, Settings).
    *   `OverviewPanel`: Real-time gauges (CircularGauge) and sparklines.
    *   `ProcessList`: Sortable table of active apps.
    *   `TimelineView`: Activity timeline grouped by hour.
    *   `HistoryView`: Historical charts with time range selection.
    *   `SettingsPanel`: Tracking preferences and data management.
- [ ] Theme: `bg-slate-950`, `text-slate-100`, `emerald-500` primary color.

### 3. Wiring Frontend to Backend
- [ ] Define Tauri Commands in Rust (`get_current_metrics`, `get_history`).
- [ ] Create TypeScript interfaces matching Rust structs.
- [ ] Replace UI mock data with `invoke('command_name')`.

## Usage
To run the full stack:
1.  **Daemon**: `cargo run -p daemon --release` (keeps recording in background).
2.  **UI**: `npm run tauri dev` (visualizes the data).
