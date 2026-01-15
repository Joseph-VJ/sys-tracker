import { useEffect, useState } from 'react';
import { Cpu, Zap, Thermometer, Clock, Monitor } from 'lucide-react';
import { AreaChart, Area, XAxis, YAxis, ResponsiveContainer, Tooltip } from 'recharts';
import { CircularGauge } from './CircularGauge';
import { MetricCard } from './MetricCard';
import { api } from '../services/api';
import type { HardwareMetrics, TimeSeriesData, ActiveWindow } from '../types';

export function OverviewPanel() {
  const [metrics, setMetrics] = useState<HardwareMetrics>({
    timestamp: new Date(),
    cpu: { usagePercent: 0, temperature: 0, coreCount: 0, frequency: 0 },
    memory: { usedMb: 0, totalMb: 0, usagePercent: 0 },
    gpu: undefined
  });
  const [cpuHistory, setCpuHistory] = useState<TimeSeriesData[]>([]);
  const [activeWindow] = useState<ActiveWindow | null>(null);

  useEffect(() => {
    const fetchData = async () => {
      const current = await api.getCurrentMetrics();
      const power = await api.getPowerStats(1); // Latest power/temp

      // Calculate memory totals in MB
      const usedMb = Math.round(current.memory_used / 1024 / 1024);
      const totalMb = Math.round(current.memory_total / 1024 / 1024);
      const memPercent = totalMb > 0 ? (usedMb / totalMb) * 100 : 0;

      // Update metrics state
      setMetrics({
        timestamp: new Date(),
        cpu: {
          usagePercent: current.cpu_usage,
          temperature: power.cpu_temp_c || 0,
          coreCount: current.cpu_count,
          frequency: 0 // Not currently available via simple sysinfo call
        },
        memory: {
          usedMb,
          totalMb,
          usagePercent: memPercent
        },
        gpu: power.gpu_power_watts !== undefined ? {
          name: 'NVIDIA GPU', // Generic name if detected
          usagePercent: 0, // Usage not always in power stats, need system metrics
          temperature: power.gpu_temp_c || 0,
          memoryUsedMb: 0,
          memoryTotalMb: 0,
          powerWatts: power.gpu_power_watts || 0
        } : undefined
      });

      // Update CPU History
      setCpuHistory((prev) => {
        const newData = [...prev, { timestamp: new Date(), value: current.cpu_usage }];
        if (newData.length > 30) newData.shift(); // Keep last 30 points
        return newData;
      });
    };

    fetchData(); // Initial call
    const interval = setInterval(fetchData, 2000);

    return () => clearInterval(interval);
  }, []);

  const chartData = cpuHistory.map((d) => ({
    time: d.timestamp.toLocaleTimeString(),
    value: d.value,
  }));

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-semibold text-white">System Overview</h2>
          <p className="text-slate-400 text-sm mt-1">Real-time performance metrics</p>
        </div>
        {activeWindow && (
          <div className="flex items-center gap-2 bg-slate-800/50 rounded-lg px-4 py-2 border border-slate-700/50">
            <Monitor size={16} className="text-emerald-400" />
            <span className="text-sm text-slate-300">{activeWindow.process_name}</span>
            <span className="text-xs text-slate-500">- {activeWindow.window_title}</span>
          </div>
        )}
      </div>

      <div className="grid grid-cols-3 gap-6">
        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50 flex items-center justify-center">
          <CircularGauge
            value={metrics.cpu.usagePercent}
            label="CPU Usage"
            sublabel={`${metrics.cpu.coreCount} cores`}
            color="emerald"
            size="lg"
          />
        </div>
        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50 flex items-center justify-center">
          <CircularGauge
            value={metrics.memory.usagePercent}
            label="Memory Usage"
            sublabel={`${(metrics.memory.usedMb / 1024).toFixed(1)} / ${(metrics.memory.totalMb / 1024).toFixed(0)} GB`}
            color="blue"
            size="lg"
          />
        </div>
        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50 flex items-center justify-center">
          <CircularGauge
            value={metrics.gpu?.usagePercent ?? 0}
            label="GPU Usage"
            sublabel={metrics.gpu?.name ?? 'No GPU detected'}
            color="amber"
            size="lg"
          />
        </div>
      </div>

      <div className="grid grid-cols-4 gap-4">
        <MetricCard
          title="CPU Temperature"
          value={`${metrics.cpu.temperature.toFixed(1)}°C`}
          subtitle="Core Average"
          icon={<Thermometer size={20} />}
          color="emerald"
        />
        <MetricCard
          title="GPU Temperature"
          value={`${metrics.gpu?.temperature.toFixed(1) ?? 'N/A'}°C`}
          subtitle={metrics.gpu?.name ?? 'N/A'}
          icon={<Cpu size={20} />}
          color="amber"
        />
        <MetricCard
          title="Power Draw"
          value={`${metrics.gpu?.powerWatts.toFixed(0) ?? 0}W`}
          subtitle="GPU power consumption"
          icon={<Zap size={20} />}
          color="blue"
        />
        <MetricCard
          title="Uptime"
          value="--:--"
          subtitle="System uptime"
          icon={<Clock size={20} />}
          color="rose"
        />
      </div>

      <div className="grid grid-cols-2 gap-6">
        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
          <h3 className="text-sm font-medium text-white mb-4">CPU Usage History</h3>
          <div className="h-48">
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={chartData}>
                <defs>
                  <linearGradient id="cpuGradient" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#10b981" stopOpacity={0.3} />
                    <stop offset="95%" stopColor="#10b981" stopOpacity={0} />
                  </linearGradient>
                </defs>
                <XAxis
                  dataKey="time"
                  stroke="#475569"
                  fontSize={10}
                  tickLine={false}
                  axisLine={false}
                />
                <YAxis
                  stroke="#475569"
                  fontSize={10}
                  tickLine={false}
                  axisLine={false}
                  domain={[0, 100]}
                  tickFormatter={(v) => `${v}%`}
                />
                <Tooltip
                  contentStyle={{
                    backgroundColor: '#1e293b',
                    border: '1px solid #334155',
                    borderRadius: '8px',
                    fontSize: '12px',
                  }}
                  labelStyle={{ color: '#94a3b8' }}
                  itemStyle={{ color: '#10b981' }}
                />
                <Area
                  type="monotone"
                  dataKey="value"
                  stroke="#10b981"
                  strokeWidth={2}
                  fill="url(#cpuGradient)"
                />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
          <h3 className="text-sm font-medium text-white mb-4">Storage</h3>
          <div className="space-y-4">
            {/* Storage info not available in current API yet, using placeholder or could remove */}
            <StorageBar label="System (C:)" used={0} total={100} color="emerald" />
          </div>
        </div>
      </div>
    </div>
  );
}

interface StorageBarProps {
  label: string;
  used: number;
  total: number;
  color: 'emerald' | 'blue' | 'amber';
}

function StorageBar({ label, used, total, color }: StorageBarProps) {
  const percentage = total > 0 ? (used / total) * 100 : 0;
  const colorClass = {
    emerald: 'bg-emerald-500',
    blue: 'bg-blue-500',
    amber: 'bg-amber-500',
  }[color];

  return (
    <div>
      <div className="flex justify-between text-sm mb-2">
        <span className="text-slate-300">{label}</span>
        <span className="text-slate-500">{used} GB / {total} GB</span>
      </div>
      <div className="h-2 bg-slate-700 rounded-full overflow-hidden">
        <div
          className={`h-full ${colorClass} rounded-full transition-all duration-500`}
          style={{ width: `${percentage}%` }}
        />
      </div>
    </div>
  );
}
