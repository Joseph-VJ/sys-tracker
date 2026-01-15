import { useState } from 'react';
import { Sidebar } from './components/Sidebar';
import { OverviewPanel } from './components/OverviewPanel';
import { ProcessList } from './components/ProcessList';
import { TimelineView } from './components/TimelineView';
import { HistoryView } from './components/HistoryView';
import { SettingsPanel } from './components/SettingsPanel';
import type { ViewType } from './types';
import './index.css';

function App() {
  const [currentView, setCurrentView] = useState<ViewType>('overview');

  const renderView = () => {
    switch (currentView) {
      case 'overview':
        return <OverviewPanel />;
      case 'processes':
        return <ProcessList />;
      case 'timeline':
        return <TimelineView />;
      case 'history':
        return <HistoryView />;
      case 'settings':
        return <SettingsPanel />;
      default:
        return <OverviewPanel />;
    }
  };

  return (
    <div className="min-h-screen bg-slate-950 flex">
      <Sidebar currentView={currentView} onViewChange={setCurrentView} />
      <main className="flex-1 overflow-auto">
        <div className="p-8">{renderView()}</div>
      </main>
    </div>
  );
}

export default App;
