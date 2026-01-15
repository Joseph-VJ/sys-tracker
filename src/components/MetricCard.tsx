import type { ReactNode } from 'react';

interface MetricCardProps {
  title: string;
  value: string | number;
  subtitle?: string;
  icon: ReactNode;
  trend?: {
    value: number;
    isPositive: boolean;
  };
  color?: 'emerald' | 'blue' | 'amber' | 'rose';
}

const colorClasses = {
  emerald: {
    bg: 'bg-emerald-500/10',
    icon: 'text-emerald-400',
    trend: 'text-emerald-400',
  },
  blue: {
    bg: 'bg-blue-500/10',
    icon: 'text-blue-400',
    trend: 'text-blue-400',
  },
  amber: {
    bg: 'bg-amber-500/10',
    icon: 'text-amber-400',
    trend: 'text-amber-400',
  },
  rose: {
    bg: 'bg-rose-500/10',
    icon: 'text-rose-400',
    trend: 'text-rose-400',
  },
};

export function MetricCard({ title, value, subtitle, icon, trend, color = 'emerald' }: MetricCardProps) {
  const colors = colorClasses[color];

  return (
    <div className="bg-slate-800/50 rounded-xl p-5 border border-slate-700/50">
      <div className="flex items-start justify-between mb-4">
        <div className={`${colors.bg} p-3 rounded-lg`}>
          <span className={colors.icon}>{icon}</span>
        </div>
        {trend && (
          <span className={`text-sm ${trend.isPositive ? 'text-emerald-400' : 'text-rose-400'}`}>
            {trend.isPositive ? '+' : ''}{trend.value}%
          </span>
        )}
      </div>
      <div>
        <p className="text-2xl font-semibold text-white mb-1">{value}</p>
        <p className="text-sm text-slate-400">{title}</p>
        {subtitle && <p className="text-xs text-slate-500 mt-1">{subtitle}</p>}
      </div>
    </div>
  );
}
