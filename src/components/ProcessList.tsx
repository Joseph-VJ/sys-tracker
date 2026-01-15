import { useState, useEffect, useMemo } from 'react';
import { Search, ChevronUp, ChevronDown, RefreshCw } from 'lucide-react';
import { formatDuration, formatBytes } from '../services/mockData';
import { api } from '../services/api';
import type { Process } from '../types';

type SortField = 'name' | 'cpuPercent' | 'memoryMb' | 'runtime';
type SortDirection = 'asc' | 'desc';

export function ProcessList() {
  const [processes, setProcesses] = useState<Process[]>([]);
  const [searchQuery, setSearchQuery] = useState('');
  const [sortField, setSortField] = useState<SortField>('cpuPercent');
  const [sortDirection, setSortDirection] = useState<SortDirection>('desc');

  const fetchProcesses = async () => {
    try {
      const data = await api.getProcesses();
      const mapped: Process[] = data.map((p) => ({
        pid: p.pid,
        name: p.name,
        cpuPercent: p.cpu_percent,
        memoryMb: p.memory_bytes / 1024 / 1024,
        memoryPercent: 0, // Not available directly without total mem
        status: 'running', // Placeholder
        startTime: new Date(), // Placeholder
        runtime: 0 // Placeholder
      }));
      setProcesses(mapped);
    } catch (error) {
      console.error('Failed to fetch processes:', error);
    }
  };

  useEffect(() => {
    fetchProcesses();
    const interval = setInterval(fetchProcesses, 2000); // Refresh every 2s
    return () => clearInterval(interval);
  }, []);

  const handleSort = (field: SortField) => {
    if (sortField === field) {
      setSortDirection((d) => (d === 'asc' ? 'desc' : 'asc'));
    } else {
      setSortField(field);
      setSortDirection('desc');
    }
  };

  const filteredAndSorted = useMemo(() => {
    let result = [...processes];

    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      result = result.filter((p) => p.name.toLowerCase().includes(query));
    }

    result.sort((a, b) => {
      const aVal = a[sortField];
      const bVal = b[sortField];

      if (typeof aVal === 'string' && typeof bVal === 'string') {
        return sortDirection === 'asc'
          ? aVal.localeCompare(bVal)
          : bVal.localeCompare(aVal);
      }

      return sortDirection === 'asc'
        ? (aVal as number) - (bVal as number)
        : (bVal as number) - (aVal as number);
    });

    return result;
  }, [processes, searchQuery, sortField, sortDirection]);

  const totalCpu = processes.reduce((sum, p) => sum + p.cpuPercent, 0);
  const totalMemory = processes.reduce((sum, p) => sum + p.memoryMb, 0);

  const SortIcon = ({ field }: { field: SortField }) => {
    if (sortField !== field) return null;
    return sortDirection === 'asc' ? (
      <ChevronUp size={14} className="ml-1" />
    ) : (
      <ChevronDown size={14} className="ml-1" />
    );
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-semibold text-white">Running Processes</h2>
          <p className="text-slate-400 text-sm mt-1">
            {processes.length} processes using {totalCpu.toFixed(1)}% CPU and {formatBytes(totalMemory)}
          </p>
        </div>
        <button
          onClick={() => fetchProcesses()}
          className="flex items-center gap-2 px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 rounded-lg transition-colors"
        >
          <RefreshCw size={16} />
          Refresh
        </button>
      </div>

      <div className="relative">
        <Search size={18} className="absolute left-4 top-1/2 -translate-y-1/2 text-slate-500" />
        <input
          type="text"
          placeholder="Search processes..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="w-full bg-slate-800/50 border border-slate-700/50 rounded-lg pl-12 pr-4 py-3 text-slate-300 placeholder-slate-500 focus:outline-none focus:border-emerald-500/50 transition-colors"
        />
      </div>

      <div className="bg-slate-800/50 rounded-xl border border-slate-700/50 overflow-hidden">
        <table className="w-full">
          <thead>
            <tr className="border-b border-slate-700/50">
              <th
                className="px-6 py-4 text-left text-xs font-medium text-slate-400 uppercase tracking-wider cursor-pointer hover:text-slate-300"
                onClick={() => handleSort('name')}
              >
                <div className="flex items-center">
                  Process Name
                  <SortIcon field="name" />
                </div>
              </th>
              <th className="px-6 py-4 text-left text-xs font-medium text-slate-400 uppercase tracking-wider">
                PID
              </th>
              <th
                className="px-6 py-4 text-left text-xs font-medium text-slate-400 uppercase tracking-wider cursor-pointer hover:text-slate-300"
                onClick={() => handleSort('cpuPercent')}
              >
                <div className="flex items-center">
                  CPU
                  <SortIcon field="cpuPercent" />
                </div>
              </th>
              <th
                className="px-6 py-4 text-left text-xs font-medium text-slate-400 uppercase tracking-wider cursor-pointer hover:text-slate-300"
                onClick={() => handleSort('memoryMb')}
              >
                <div className="flex items-center">
                  Memory
                  <SortIcon field="memoryMb" />
                </div>
              </th>
              <th
                className="px-6 py-4 text-left text-xs font-medium text-slate-400 uppercase tracking-wider cursor-pointer hover:text-slate-300"
                onClick={() => handleSort('runtime')}
              >
                <div className="flex items-center">
                  Runtime
                  <SortIcon field="runtime" />
                </div>
              </th>
              <th className="px-6 py-4 text-left text-xs font-medium text-slate-400 uppercase tracking-wider">
                Status
              </th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-700/50">
            {filteredAndSorted.map((process) => (
              <tr
                key={process.pid}
                className="hover:bg-slate-700/30 transition-colors"
              >
                <td className="px-6 py-4">
                  <span className="text-sm font-medium text-white">{process.name}</span>
                </td>
                <td className="px-6 py-4">
                  <span className="text-sm text-slate-400">{process.pid}</span>
                </td>
                <td className="px-6 py-4">
                  <div className="flex items-center gap-2">
                    <div className="w-16 h-1.5 bg-slate-700 rounded-full overflow-hidden">
                      <div
                        className={`h-full rounded-full transition-all ${process.cpuPercent > 50 ? 'bg-rose-500' :
                          process.cpuPercent > 20 ? 'bg-amber-500' : 'bg-emerald-500'
                          }`}
                        style={{ width: `${Math.min(process.cpuPercent, 100)}%` }}
                      />
                    </div>
                    <span className="text-sm text-slate-300 w-12">
                      {process.cpuPercent.toFixed(1)}%
                    </span>
                  </div>
                </td>
                <td className="px-6 py-4">
                  <span className="text-sm text-slate-300">{formatBytes(process.memoryMb)}</span>
                </td>
                <td className="px-6 py-4">
                  <span className="text-sm text-slate-400">{formatDuration(process.runtime)}</span>
                </td>
                <td className="px-6 py-4">
                  <span
                    className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium ${process.status === 'running'
                      ? 'bg-emerald-500/10 text-emerald-400'
                      : 'bg-slate-500/10 text-slate-400'
                      }`}
                  >
                    {process.status}
                  </span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
