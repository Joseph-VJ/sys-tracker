import { useState, useMemo } from 'react';
import { Calendar, Clock, ChevronLeft, ChevronRight, Filter } from 'lucide-react';
import { generateMockActiveWindows, formatDuration } from '../services/mockData';
import type { WindowSession } from '../types';

const APP_COLORS: Record<string, string> = {
  'Visual Studio Code': '#007ACC',
  'Chrome': '#4285F4',
  'Firefox': '#FF7139',
  'Slack': '#4A154B',
  'Discord': '#5865F2',
  'Spotify': '#1DB954',
  'Terminal': '#241F31',
  'Finder': '#0078D4',
  'System Settings': '#64748B',
  'Activity Monitor': '#10B981',
  'Docker Desktop': '#2496ED',
  'Postman': '#FF6C37',
  'Figma': '#F24E1E',
  'Notion': '#000000',
  'Zoom': '#2D8CFF',
};

const getAppColor = (appName: string): string => {
  return APP_COLORS[appName] || '#6366f1';
};

export function TimelineView() {
  const [windows] = useState<WindowSession[]>(generateMockActiveWindows(30));
  const [selectedDate, setSelectedDate] = useState(new Date());
  const [selectedApp, setSelectedApp] = useState<string | null>(null);

  const uniqueApps = useMemo(() => {
    const apps = new Set(windows.map((w) => w.process_name));
    return Array.from(apps).sort();
  }, [windows]);

  const filteredWindows = useMemo(() => {
    if (!selectedApp) return windows;
    return windows.filter((w) => w.process_name === selectedApp);
  }, [windows, selectedApp]);

  const groupedByHour = useMemo(() => {
    const groups: Record<string, WindowSession[]> = {};
    filteredWindows.forEach((w) => {
      const hour = w.startTime.getHours();
      const key = `${hour.toString().padStart(2, '0')}:00`;
      if (!groups[key]) groups[key] = [];
      groups[key].push(w);
    });
    return groups;
  }, [filteredWindows]);

  const totalTrackedTime = windows.reduce((sum, w) => sum + w.duration, 0);

  const appSummary = useMemo(() => {
    const summary: Record<string, number> = {};
    windows.forEach((w) => {
      summary[w.process_name] = (summary[w.process_name] || 0) + w.duration;
    });
    return Object.entries(summary)
      .map(([name, time]) => ({ name, time }))
      .sort((a, b) => b.time - a.time);
  }, [windows]);

  const navigateDate = (days: number) => {
    const newDate = new Date(selectedDate);
    newDate.setDate(newDate.getDate() + days);
    setSelectedDate(newDate);
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-semibold text-white">Activity Timeline</h2>
          <p className="text-slate-400 text-sm mt-1">
            Total tracked time: {formatDuration(totalTrackedTime)}
          </p>
        </div>
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-2 bg-slate-800/50 rounded-lg px-3 py-2 border border-slate-700/50">
            <button
              onClick={() => navigateDate(-1)}
              className="p-1 hover:bg-slate-700 rounded transition-colors"
            >
              <ChevronLeft size={16} className="text-slate-400" />
            </button>
            <div className="flex items-center gap-2 px-2">
              <Calendar size={16} className="text-slate-400" />
              <span className="text-sm text-slate-300">
                {selectedDate.toLocaleDateString('en-US', {
                  weekday: 'short',
                  month: 'short',
                  day: 'numeric',
                })}
              </span>
            </div>
            <button
              onClick={() => navigateDate(1)}
              className="p-1 hover:bg-slate-700 rounded transition-colors"
            >
              <ChevronRight size={16} className="text-slate-400" />
            </button>
          </div>
        </div>
      </div>

      <div className="grid grid-cols-4 gap-6">
        <div className="col-span-3 space-y-4">
          <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
            <div className="flex items-center justify-between mb-6">
              <h3 className="text-sm font-medium text-white">Timeline</h3>
              <div className="flex items-center gap-2">
                <Filter size={14} className="text-slate-500" />
                <select
                  value={selectedApp || ''}
                  onChange={(e) => setSelectedApp(e.target.value || null)}
                  className="bg-slate-700 border-0 rounded-lg px-3 py-1.5 text-sm text-slate-300 focus:outline-none focus:ring-2 focus:ring-emerald-500"
                >
                  <option value="">All Apps</option>
                  {uniqueApps.map((app) => (
                    <option key={app} value={app}>
                      {app}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            <div className="space-y-6">
              {Object.entries(groupedByHour)
                .sort(([a], [b]) => a.localeCompare(b))
                .map(([hour, hourWindows]) => (
                  <div key={hour} className="relative">
                    <div className="flex items-start gap-4">
                      <div className="w-14 text-xs text-slate-500 pt-1">{hour}</div>
                      <div className="flex-1 space-y-2">
                        {hourWindows.map((window) => (
                          <div
                            key={window.id}
                            className="group relative bg-slate-700/50 rounded-lg p-4 hover:bg-slate-700/70 transition-colors cursor-pointer"
                          >
                            <div className="flex items-start gap-3">
                              <div
                                className="w-1 h-full absolute left-0 top-0 bottom-0 rounded-l-lg"
                                style={{ backgroundColor: getAppColor(window.process_name) }}
                              />
                              <div className="flex-1 pl-2">
                                <div className="flex items-center justify-between">
                                  <span className="text-sm font-medium text-white">
                                    {window.process_name}
                                  </span>
                                  <span className="text-xs text-slate-400">
                                    {formatDuration(window.duration)}
                                  </span>
                                </div>
                                <p className="text-xs text-slate-400 mt-1 truncate">
                                  {window.window_title}
                                </p>
                                <div className="flex items-center gap-2 mt-2">
                                  <Clock size={12} className="text-slate-500" />
                                  <span className="text-xs text-slate-500">
                                    {window.startTime.toLocaleTimeString([], {
                                      hour: '2-digit',
                                      minute: '2-digit',
                                    })}{' '}
                                    -{' '}
                                    {window.endTime?.toLocaleTimeString([], {
                                      hour: '2-digit',
                                      minute: '2-digit',
                                    })}
                                  </span>
                                </div>
                              </div>
                            </div>
                          </div>
                        ))}
                      </div>
                    </div>
                  </div>
                ))}
            </div>
          </div>
        </div>

        <div className="space-y-4">
          <div className="bg-slate-800/50 rounded-xl p-5 border border-slate-700/50">
            <h3 className="text-sm font-medium text-white mb-4">Daily Summary</h3>
            <div className="space-y-4">
              <div className="text-center py-4 border-b border-slate-700/50">
                <p className="text-3xl font-bold text-white">{formatDuration(totalTrackedTime)}</p>
                <p className="text-xs text-slate-500 mt-1">Total Active Time</p>
              </div>
              <div className="grid grid-cols-2 gap-4 text-center">
                <div>
                  <p className="text-lg font-semibold text-white">{windows.length}</p>
                  <p className="text-xs text-slate-500">Sessions</p>
                </div>
                <div>
                  <p className="text-lg font-semibold text-white">{uniqueApps.length}</p>
                  <p className="text-xs text-slate-500">Apps Used</p>
                </div>
              </div>
            </div>
          </div>

          <div className="bg-slate-800/50 rounded-xl p-5 border border-slate-700/50">
            <h3 className="text-sm font-medium text-white mb-4">App Breakdown</h3>
            <div className="space-y-3">
              {appSummary.slice(0, 6).map((app) => (
                <button
                  key={app.name}
                  onClick={() => setSelectedApp(selectedApp === app.name ? null : app.name)}
                  className={`w-full flex items-center gap-3 p-2 rounded-lg transition-colors ${selectedApp === app.name
                      ? 'bg-slate-700'
                      : 'hover:bg-slate-700/50'
                    }`}
                >
                  <div
                    className="w-3 h-3 rounded-full flex-shrink-0"
                    style={{ backgroundColor: getAppColor(app.name) }}
                  />
                  <div className="flex-1 text-left">
                    <p className="text-xs font-medium text-white truncate">{app.name}</p>
                    <p className="text-xs text-slate-500">{formatDuration(app.time)}</p>
                  </div>
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
