
import { invoke } from '@tauri-apps/api/core';
import type {
    CurrentMetrics,
    ProcessSummary,
    SystemMetrics,
    Session,
    DaemonStatus,
    ProcessMetrics
} from '../types/index';

// Re-export types for convenience
export type { CurrentMetrics, ProcessSummary, SystemMetrics, Session, DaemonStatus, ProcessMetrics };

export const api = {
    // Real-time metrics
    getCurrentMetrics: async (): Promise<CurrentMetrics> => {
        try {
            return await invoke('get_current_metrics');
        } catch (e) {
            console.error('Failed to get current metrics', e);
            return { cpu_usage: 0, memory_used: 0, memory_total: 0, cpu_count: 0 };
        }
    },

    // Daemon status
    getDaemonStatus: async (): Promise<DaemonStatus> => {
        try {
            return await invoke('get_daemon_status');
        } catch (e) {
            return { is_running: false, db_size_bytes: 0, last_update_timestamp: 0 };
        }
    },

    // Real-time process list
    getProcesses: async (): Promise<ProcessMetrics[]> => {
        try {
            return await invoke('get_processes');
        } catch (e) {
            console.error('Failed to get processes', e);
            return [];
        }
    },

    // Top processes
    getTopProcesses: async (limit: number = 20): Promise<ProcessSummary[]> => {
        try {
            return await invoke('get_top_processes', { limit });
        } catch (e) {
            console.error('Failed to get top processes', e);
            return [];
        }
    },

    // Process history
    getProcessHistory: async (pid: number, rangeStr: string): Promise<any[]> => {
        // Map time range string to seconds (1h, 6h, 24h)
        const durationMap: Record<string, number> = {
            '1h': 3600,
            '6h': 3600 * 6,
            '24h': 3600 * 24,
            '7d': 3600 * 24 * 7
        };
        const duration = durationMap[rangeStr] || 3600;

        try {
            return await invoke('get_process_history', { pid, durationSeconds: duration });
        } catch (e) {
            console.error('Failed to get process history', e);
            return [];
        }
    },

    // Realtime system metrics history (last x seconds)
    getRealtimeHistory: async (duration: number = 60): Promise<SystemMetrics[]> => {
        try {
            const data = await invoke<SystemMetrics[]>('get_realtime_metrics', { durationSeconds: duration });
            // Ensure timestamps are Date objects if needed, but Tauri usually passes numbers/strings
            return data;
        } catch (e) {
            console.error('Failed to get realtime history', e);
            return [];
        }
    },

    // Power stats
    getPowerStats: async (duration: number = 3600): Promise<any> => {
        try {
            return await invoke('get_power_stats', { durationSeconds: duration });
        } catch (e) {
            console.error('Failed to get power stats', e);
            return {
                timestamps: [],
                gpu_power: [],
                gpu_temp: [],
                avg_power: 0,
                max_power: 0,
                total_energy_kwh: 0,
                estimated_cost: 0
            };
        }
    },

    // App usage stats
    getAppUsage: async (duration: number = 3600 * 24): Promise<any[]> => {
        try {
            return await invoke('get_app_usage', { durationSeconds: duration });
        } catch (e) {
            console.error('Failed to get app usage', e);
            return [];
        }
    }
};
