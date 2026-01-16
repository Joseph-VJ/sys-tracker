# System Monitor

An ultra-lightweight system monitoring application built with Tauri 2.0, Rust, and React. Runs completely offline and tracks comprehensive hardware usage data with Task Manager-level accuracy.

**Design Reference**: This project follows the UI/UX design patterns from [Joseph-VJ/sys](https://github.com/Joseph-VJ/sys) - a modern system activity tracker with the "SystemPulse" aesthetic featuring dark mode, emerald/blue accents, and glassmorphism effects.

## Features

- **Ultra-Lightweight**: <15MB RAM footprint, <0.5% CPU usage
- **Task Manager Accuracy**: Uses low-level system APIs for precise metrics
- **Complete Offline Operation**: All data stored locally in SQLite
- **Comprehensive Monitoring**:
  - CPU usage (per-core, user/system time)
  - Memory (physical, virtual, swap)
  - Disk I/O and storage
  - Network interfaces and bandwidth
  - Temperature sensors (requires admin on Windows)
  - Per-process resource tracking
- **Session Tracking**: Boot, shutdown, sleep, wake events
- **Windows Service**: Auto-starts on boot, runs without user login
- **Time-Series Compression**: LZ4 + Gorilla encoding for efficient storage
- **Data Rollups**: Multi-tier aggregation (raw → minute → hour → day)
- **Export**: CSV and JSON export for historical data

## Prerequisites

1. **Rust** (latest stable): https://rustup.rs/
   ```powershell
   winget install Rustlang.Rustup
   # or download from https://rustup.rs/
   ```

2. **Node.js** (v18+): https://nodejs.org/
   ```powershell
   winget install OpenJS.NodeJS.LTS
   ```

3. **Windows Build Tools** (for native dependencies):
   ```powershell
   # Install Visual Studio Build Tools or Visual Studio with C++ workload
   winget install Microsoft.VisualStudio.2022.BuildTools
   # Then run Visual Studio Installer and add "Desktop development with C++"
   ```

4. **WebView2** (usually pre-installed on Windows 10/11):
   - Windows 10/11 has this by default
   - If not, download from Microsoft

## Installation

1. Clone the repository:
   ```powershell
   git clone <repository-url>
   cd tracker-app-for-system-data
   ```

2. Install npm dependencies:
   ```powershell
   npm install
   ```

3. Build the application:
   ```powershell
   npm run tauri build
   ```
   The Windows installer and `system-monitor.exe` will be generated under:
   `src-tauri/target/release/bundle/`.

   For development with hot reload:
   ```powershell
   npm run tauri dev
   ```

## Project Structure

```
tracker-app-for-system-data/
├── src/                          # React frontend
│   ├── components/
│   │   ├── Dashboard.tsx         # Main dashboard view
│   │   ├── ProcessView.tsx       # Per-process monitoring
│   │   ├── HistoryView.tsx       # Historical data & export
│   │   ├── SessionView.tsx       # Session event timeline
│   │   ├── SettingsView.tsx      # Service management
│   │   └── ...                   # Chart components
│   ├── App.tsx                   # Main React app
│   └── types.ts                  # TypeScript definitions
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs               # Entry point & system tray
│   │   ├── database.rs           # SQLite schema & queries
│   │   ├── collector.rs          # Metrics collection
│   │   ├── session.rs            # Session tracking
│   │   ├── process_monitor.rs    # Per-process monitoring
│   │   ├── service.rs            # Windows Service
│   │   ├── compression.rs        # Time-series compression
│   │   └── commands.rs           # Tauri IPC commands
│   ├── Cargo.toml                # Rust dependencies
│   └── tauri.conf.json           # Tauri configuration
└── package.json                  # npm dependencies
```

## Usage

### Running as Desktop App

1. Launch the application from Start Menu or desktop shortcut
2. The app minimizes to system tray when closed
3. Click the tray icon to show/hide the dashboard

### Installing as Windows Service

For continuous monitoring (even when not logged in):

1. Open the Settings view in the dashboard
2. Click "Install Service" (requires admin privileges)
3. The service will auto-start on boot

Or via command line (as Administrator):
```powershell
# Install and start the service
.\system-monitor.exe --service install
.\system-monitor.exe --service start

# Other commands
.\system-monitor.exe --service stop
.\system-monitor.exe --service uninstall
```

### Exporting Data

1. Go to the History view
2. Select your time range
3. Choose export format (CSV or JSON)
4. Click the export button

## Storage

Data is stored in SQLite at:
- **Windows**: `%LOCALAPPDATA%\system-monitor\metrics.db`
- **Linux**: `~/.local/share/system-monitor/metrics.db`
- **macOS**: `~/Library/Application Support/system-monitor/metrics.db`

### Retention Policy

| Tier | Granularity | Retention |
|------|-------------|-----------|
| Raw | 1 second | 7 days |
| Minute | 1 minute | 30 days |
| Hour | 1 hour | 1 year |
| Day | 1 day | Forever |

## Performance

- **Memory**: ~10-15MB (thanks to system WebView)
- **CPU**: <0.5% average (adaptive refresh rate)
- **Disk**: ~50-100MB/year with compression
- **Network**: Zero (completely offline)

## Privacy

All data stays on your machine:
- No network connections
- No telemetry
- No cloud sync
- Database is local SQLite

## Development

```powershell
# Start development server with hot reload
npm run tauri dev

# Run frontend only
npm run dev

# Build for production
npm run tauri build

# Build release with optimizations
npm run tauri build --release
```

## Troubleshooting

### Temperature sensors not showing
- Run as Administrator for full sensor access
- Some sensors require WMI or OpenHardwareMonitor integration

### Service won't install
- Ensure you're running as Administrator
- Check Windows Event Viewer for detailed errors

### High memory usage
- Check if data rollup is running (Settings → Database Stats)
- Manually trigger cleanup if needed

## License

MIT License - see LICENSE file for details

## Acknowledgments

- [Tauri](https://tauri.app/) - Desktop framework
- [sysinfo](https://github.com/GuillaumeGomez/sysinfo) - Cross-platform system info
- [rusqlite](https://github.com/rusqlite/rusqlite) - SQLite bindings for Rust
- [React](https://react.dev/) - UI framework
- [Tailwind CSS](https://tailwindcss.com/) - Styling
