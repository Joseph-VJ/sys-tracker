import { useState } from 'react';
import { Save, Trash2, Download, Upload, Shield, Database, Clock } from 'lucide-react';
import type { Settings } from '../types';

export function SettingsPanel() {
  const [settings, setSettings] = useState<Settings>({
    pollingInterval: 5,
    retentionDays: 30,
    excludedApps: ['System Preferences', 'Login Window'],
    autoStart: true,
    minimizeToTray: true,
    darkMode: true,
  });
  const [newExcludedApp, setNewExcludedApp] = useState('');
  const [saved, setSaved] = useState(false);

  const handleSave = () => {
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  const addExcludedApp = () => {
    if (newExcludedApp && !settings.excludedApps.includes(newExcludedApp)) {
      setSettings({
        ...settings,
        excludedApps: [...settings.excludedApps, newExcludedApp],
      });
      setNewExcludedApp('');
    }
  };

  const removeExcludedApp = (app: string) => {
    setSettings({
      ...settings,
      excludedApps: settings.excludedApps.filter((a) => a !== app),
    });
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-semibold text-white">Settings</h2>
          <p className="text-slate-400 text-sm mt-1">Configure tracking preferences and data management</p>
        </div>
        <button
          onClick={handleSave}
          className={`flex items-center gap-2 px-5 py-2.5 rounded-lg transition-all ${saved
              ? 'bg-emerald-500 text-white'
              : 'bg-emerald-500/10 text-emerald-400 hover:bg-emerald-500/20'
            }`}
        >
          <Save size={16} />
          {saved ? 'Saved!' : 'Save Changes'}
        </button>
      </div>

      <div className="grid grid-cols-2 gap-6">
        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
          <div className="flex items-center gap-3 mb-6">
            <div className="p-2.5 bg-emerald-500/10 rounded-lg">
              <Clock size={20} className="text-emerald-400" />
            </div>
            <div>
              <h3 className="text-sm font-medium text-white">Tracking Settings</h3>
              <p className="text-xs text-slate-500">Configure how often data is collected</p>
            </div>
          </div>

          <div className="space-y-5">
            <div>
              <label className="block text-sm text-slate-300 mb-2">Polling Interval</label>
              <select
                value={settings.pollingInterval}
                onChange={(e) =>
                  setSettings({ ...settings, pollingInterval: Number(e.target.value) as 1 | 5 | 10 | 30 })
                }
                className="w-full bg-slate-700 border-0 rounded-lg px-4 py-3 text-slate-300 focus:outline-none focus:ring-2 focus:ring-emerald-500"
              >
                <option value={1}>Every 1 second (High accuracy)</option>
                <option value={5}>Every 5 seconds (Recommended)</option>
                <option value={10}>Every 10 seconds (Balanced)</option>
                <option value={30}>Every 30 seconds (Low impact)</option>
              </select>
              <p className="text-xs text-slate-500 mt-2">
                Lower intervals provide more accurate data but use more resources
              </p>
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-slate-300">Auto-start with system</p>
                <p className="text-xs text-slate-500">Launch tracker on boot</p>
              </div>
              <button
                onClick={() => setSettings({ ...settings, autoStart: !settings.autoStart })}
                className={`relative w-12 h-6 rounded-full transition-colors ${settings.autoStart ? 'bg-emerald-500' : 'bg-slate-600'
                  }`}
              >
                <div
                  className={`absolute top-1 w-4 h-4 bg-white rounded-full transition-transform ${settings.autoStart ? 'translate-x-7' : 'translate-x-1'
                    }`}
                />
              </button>
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-slate-300">Minimize to system tray</p>
                <p className="text-xs text-slate-500">Keep running when window is closed</p>
              </div>
              <button
                onClick={() => setSettings({ ...settings, minimizeToTray: !settings.minimizeToTray })}
                className={`relative w-12 h-6 rounded-full transition-colors ${settings.minimizeToTray ? 'bg-emerald-500' : 'bg-slate-600'
                  }`}
              >
                <div
                  className={`absolute top-1 w-4 h-4 bg-white rounded-full transition-transform ${settings.minimizeToTray ? 'translate-x-7' : 'translate-x-1'
                    }`}
                />
              </button>
            </div>
          </div>
        </div>

        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
          <div className="flex items-center gap-3 mb-6">
            <div className="p-2.5 bg-blue-500/10 rounded-lg">
              <Database size={20} className="text-blue-400" />
            </div>
            <div>
              <h3 className="text-sm font-medium text-white">Data Management</h3>
              <p className="text-xs text-slate-500">Control how data is stored and retained</p>
            </div>
          </div>

          <div className="space-y-5">
            <div>
              <label className="block text-sm text-slate-300 mb-2">Data Retention</label>
              <select
                value={settings.retentionDays}
                onChange={(e) =>
                  setSettings({ ...settings, retentionDays: Number(e.target.value) as 7 | 30 | 90 | -1 })
                }
                className="w-full bg-slate-700 border-0 rounded-lg px-4 py-3 text-slate-300 focus:outline-none focus:ring-2 focus:ring-emerald-500"
              >
                <option value={7}>Keep for 7 days</option>
                <option value={30}>Keep for 30 days</option>
                <option value={90}>Keep for 90 days</option>
                <option value={-1}>Keep forever</option>
              </select>
              <p className="text-xs text-slate-500 mt-2">
                Older data will be automatically deleted to save space
              </p>
            </div>

            <div className="pt-2 space-y-2">
              <button className="w-full flex items-center justify-center gap-2 px-4 py-3 bg-slate-700 hover:bg-slate-600 text-slate-300 rounded-lg transition-colors">
                <Download size={16} />
                Export Data (JSON)
              </button>
              <button className="w-full flex items-center justify-center gap-2 px-4 py-3 bg-slate-700 hover:bg-slate-600 text-slate-300 rounded-lg transition-colors">
                <Upload size={16} />
                Import Data
              </button>
            </div>
          </div>
        </div>

        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
          <div className="flex items-center gap-3 mb-6">
            <div className="p-2.5 bg-amber-500/10 rounded-lg">
              <Shield size={20} className="text-amber-400" />
            </div>
            <div>
              <h3 className="text-sm font-medium text-white">Privacy</h3>
              <p className="text-xs text-slate-500">Apps excluded from tracking</p>
            </div>
          </div>

          <div className="space-y-4">
            <div className="flex gap-2">
              <input
                type="text"
                value={newExcludedApp}
                onChange={(e) => setNewExcludedApp(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && addExcludedApp()}
                placeholder="Add app to exclude..."
                className="flex-1 bg-slate-700 border-0 rounded-lg px-4 py-2.5 text-sm text-slate-300 placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500"
              />
              <button
                onClick={addExcludedApp}
                className="px-4 py-2.5 bg-emerald-500/10 text-emerald-400 rounded-lg hover:bg-emerald-500/20 transition-colors text-sm"
              >
                Add
              </button>
            </div>

            <div className="space-y-2 max-h-40 overflow-y-auto">
              {settings.excludedApps.map((app) => (
                <div
                  key={app}
                  className="flex items-center justify-between bg-slate-700/50 rounded-lg px-4 py-2.5"
                >
                  <span className="text-sm text-slate-300">{app}</span>
                  <button
                    onClick={() => removeExcludedApp(app)}
                    className="p-1 text-slate-500 hover:text-rose-400 transition-colors"
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="bg-slate-800/50 rounded-xl p-6 border border-slate-700/50">
          <div className="flex items-center gap-3 mb-6">
            <div className="p-2.5 bg-rose-500/10 rounded-lg">
              <Trash2 size={20} className="text-rose-400" />
            </div>
            <div>
              <h3 className="text-sm font-medium text-white">Danger Zone</h3>
              <p className="text-xs text-slate-500">Irreversible actions</p>
            </div>
          </div>

          <div className="space-y-4">
            <div className="p-4 bg-rose-500/5 border border-rose-500/20 rounded-lg">
              <p className="text-sm text-slate-300 mb-3">
                Clear all tracking data. This action cannot be undone.
              </p>
              <button className="w-full flex items-center justify-center gap-2 px-4 py-2.5 bg-rose-500/10 text-rose-400 hover:bg-rose-500/20 rounded-lg transition-colors">
                <Trash2 size={16} />
                Clear All Data
              </button>
            </div>

            <div className="p-4 bg-slate-700/30 rounded-lg">
              <p className="text-sm text-slate-300 mb-3">
                Reset all settings to their default values.
              </p>
              <button className="w-full flex items-center justify-center gap-2 px-4 py-2.5 bg-slate-700 text-slate-300 hover:bg-slate-600 rounded-lg transition-colors">
                Reset to Defaults
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="bg-slate-800/30 rounded-xl p-6 border border-slate-700/30">
        <div className="flex items-start gap-4">
          <div className="p-3 bg-emerald-500/10 rounded-lg">
            <Shield size={24} className="text-emerald-400" />
          </div>
          <div>
            <h3 className="text-sm font-medium text-white mb-2">Privacy First</h3>
            <p className="text-sm text-slate-400 leading-relaxed">
              SystemPulse is designed with privacy as a core principle. All your activity data is stored
              locally on your device and never transmitted to any external servers. You have complete
              control over your data - export it, delete it, or keep it forever. Your productivity
              insights belong to you and only you.
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
