import type { Process, HardwareMetrics, AppUsageSummary, TimeSeriesData, WindowSession } from '../types';

const APP_NAMES = [
  'Visual Studio Code',
  'Chrome',
  'Firefox',
  'Slack',
  'Discord',
  'Spotify',
  'Terminal',
  'Finder',
  'System Settings',
  'Activity Monitor',
  'Docker Desktop',
  'Postman',
  'Figma',
  'Notion',
  'Zoom',
];

const PROCESS_NAMES = [
  'code',
  'chrome',
  'firefox',
  'slack',
  'discord',
  'spotify',
  'node',
  'python',
  'docker',
  'postgres',
  'redis-server',
  'nginx',
  'systemd',
  'kernel_task',
  'WindowServer',
];

function randomBetween(min: number, max: number): number {
  return Math.random() * (max - min) + min;
}

function randomInt(min: number, max: number): number {
  return Math.floor(randomBetween(min, max));
}

let processIdCounter = 1000;

export function generateMockProcesses(count: number = 15): Process[] {
  return PROCESS_NAMES.slice(0, count).map((name) => ({
    pid: processIdCounter++,
    name,
    cpuPercent: parseFloat(randomBetween(0, 25).toFixed(1)),
    memoryMb: randomInt(50, 2000),
    memoryPercent: parseFloat(randomBetween(0.5, 15).toFixed(1)),
    status: Math.random() > 0.1 ? 'running' : 'sleeping',
    startTime: new Date(Date.now() - randomInt(60000, 86400000)),
    runtime: randomInt(60, 86400),
  }));
}

export function generateMockHardwareMetrics(): HardwareMetrics {
  return {
    timestamp: new Date(),
    cpu: {
      usagePercent: parseFloat(randomBetween(5, 85).toFixed(1)),
      temperature: randomInt(35, 75),
      coreCount: 8,
      frequency: parseFloat(randomBetween(2.4, 4.2).toFixed(2)),
    },
    memory: {
      usedMb: randomInt(4000, 14000),
      totalMb: 16384,
      usagePercent: parseFloat(randomBetween(25, 85).toFixed(1)),
    },
    gpu: {
      name: 'NVIDIA RTX 3080',
      usagePercent: parseFloat(randomBetween(0, 60).toFixed(1)),
      temperature: randomInt(30, 70),
      memoryUsedMb: randomInt(500, 8000),
      memoryTotalMb: 10240,
      powerWatts: randomInt(15, 250),
    },
  };
}



export function generateMockActiveWindows(count: number = 20): WindowSession[] {
  const windows: WindowSession[] = [];
  let currentTime = new Date(Date.now() - 3600000 * 8);

  for (let i = 0; i < count; i++) {
    const duration = randomInt(60, 3600);
    const appName = APP_NAMES[randomInt(0, APP_NAMES.length)];

    windows.push({
      window_title: `${appName} - ${['Project', 'Document', 'Meeting', 'Chat', 'Browser'][randomInt(0, 5)]}`,
      process_name: appName,
      startTime: new Date(currentTime),
      endTime: new Date(currentTime.getTime() + duration * 1000),
      duration,
    });
    currentTime = new Date(currentTime.getTime() + duration * 1000);
  }

  return windows;
}

export function generateMockAppUsageSummary(): AppUsageSummary[] {
  return APP_NAMES.slice(0, 10).map((appName) => ({
    appName,
    totalTime: randomInt(1800, 28800),
    avgCpu: parseFloat(randomBetween(1, 15).toFixed(1)),
    avgMemory: randomInt(100, 1500),
    sessions: randomInt(1, 20),
  }));
}

export function generateMockTimeSeriesData(hours: number = 24, metricType: 'cpu' | 'memory' | 'gpu'): TimeSeriesData[] {
  const data: TimeSeriesData[] = [];
  const now = Date.now();
  const interval = 300000;

  for (let i = hours * 12; i >= 0; i--) {
    const timestamp = new Date(now - i * interval);
    let baseValue: number;

    switch (metricType) {
      case 'cpu':
        baseValue = 30 + Math.sin(i * 0.1) * 20 + randomBetween(-10, 10);
        break;
      case 'memory':
        baseValue = 50 + Math.sin(i * 0.05) * 15 + randomBetween(-5, 5);
        break;
      case 'gpu':
        baseValue = 20 + Math.sin(i * 0.15) * 25 + randomBetween(-15, 15);
        break;
    }

    data.push({
      timestamp,
      value: Math.max(0, Math.min(100, baseValue)),
    });
  }

  return data;
}

export function formatDuration(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);

  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  }
  return `${minutes}m`;
}

export function formatBytes(mb: number): string {
  if (mb >= 1024) {
    return `${(mb / 1024).toFixed(1)} GB`;
  }
  return `${mb} MB`;
}
