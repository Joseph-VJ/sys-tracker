export interface ProcessMetrics {
  id?: number;
  timestamp: string; // DateTime<Utc> comes as ISO string
  pid: number;
  name: string;
  cpu_percent: number;
  memory_bytes: number;
  disk_read_bytes: number;
  disk_write_bytes: number;
  is_foreground: boolean;
}

export interface SystemMetrics {
  id?: number;
  timestamp: string;
  cpu_usage: number;
  memory_used: number;
  memory_total: number;
  gpu_usage?: number;
  gpu_power_watts?: number;
  gpu_temp_c?: number;
  cpu_temp_c?: number;
}

export interface ProcessSummary {
  name: string;
  total_cpu_seconds: number;
  avg_memory_bytes: number;
  peak_memory_bytes: number;
  total_foreground_seconds: number;
  last_seen: string;
}

export interface Session {
  id: number;
  start_time: string;
  end_time?: string;
  is_active: boolean;
}

export interface ActiveWindow {
  timestamp: string;
  pid: number;
  process_name: string;
  window_title: string;
}

export interface AppUsageStats {
  name: string;
  icon_path?: string;
  today_foreground_seconds: number;
  today_cpu_percent_avg: number;
  today_memory_avg_mb: number;
  week_foreground_seconds: number;
}

export interface PowerStats {
  timestamp: string;
  gpu_power_watts?: number;
  cpu_power_watts?: number;
  total_power_watts?: number;
  gpu_temp_c?: number;
  cpu_temp_c?: number;
}

export interface CurrentMetrics {
  cpu_usage: number;
  memory_used: number;
  memory_total: number;
  cpu_count: number;
}

export interface DaemonStatus {
  is_running: boolean;
  db_size_bytes: number;
  last_update_timestamp: number;
}

// UI specific types adapted from the design repo
export interface Process {
  pid: number;
  name: string;
  cpuPercent: number;
  memoryMb: number;
  memoryPercent: number;
  status: 'running' | 'sleeping' | 'stopped';
  startTime: Date;
  runtime: number; // in seconds
}

export interface HardwareMetrics {
  timestamp: Date;
  cpu: {
    usagePercent: number;
    temperature: number;
    coreCount: number;
    frequency: number;
  };
  memory: {
    usedMb: number;
    totalMb: number;
    usagePercent: number;
  };
  gpu?: {
    name: string;
    usagePercent: number;
    temperature: number;
    memoryUsedMb: number;
    memoryTotalMb: number;
    powerWatts: number;
  };
}

export interface TimeSeriesData {
  timestamp: Date;
  value: number;
}

export interface AppUsageSummary {
  appName: string;
  totalTime: number;
  avgCpu: number;
  avgMemory: number;
  sessions: number;
}

export interface WindowSession {
  id?: string;
  process_name: string;
  window_title: string;
  startTime: Date;
  endTime?: Date;
  duration: number;
}

export type ViewType = 'overview' | 'processes' | 'timeline' | 'history' | 'settings';

export interface Settings {
  pollingInterval: 1 | 5 | 10 | 30;
  retentionDays: 7 | 30 | 90 | -1;
  excludedApps: string[];
  autoStart: boolean;
  minimizeToTray: boolean;
  darkMode: boolean;
}
