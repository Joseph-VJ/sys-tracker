interface CircularGaugeProps {
  value: number;
  maxValue?: number;
  label: string;
  sublabel?: string;
  color?: 'emerald' | 'blue' | 'amber' | 'rose';
  size?: 'sm' | 'md' | 'lg';
}

const colorMap = {
  emerald: { stroke: '#10b981', glow: 'rgba(16, 185, 129, 0.3)' },
  blue: { stroke: '#3b82f6', glow: 'rgba(59, 130, 246, 0.3)' },
  amber: { stroke: '#f59e0b', glow: 'rgba(245, 158, 11, 0.3)' },
  rose: { stroke: '#f43f5e', glow: 'rgba(244, 63, 94, 0.3)' },
};

const sizeMap = {
  sm: { size: 100, stroke: 8, fontSize: 'text-xl' },
  md: { size: 140, stroke: 10, fontSize: 'text-2xl' },
  lg: { size: 180, stroke: 12, fontSize: 'text-3xl' },
};

export function CircularGauge({
  value,
  maxValue = 100,
  label,
  sublabel,
  color = 'emerald',
  size = 'md',
}: CircularGaugeProps) {
  const { size: svgSize, stroke, fontSize } = sizeMap[size];
  const { stroke: strokeColor, glow } = colorMap[color];

  const radius = (svgSize - stroke) / 2;
  const circumference = 2 * Math.PI * radius;
  const percentage = Math.min((value / maxValue) * 100, 100);
  const offset = circumference - (percentage / 100) * circumference;

  return (
    <div className="flex flex-col items-center">
      <div className="relative" style={{ width: svgSize, height: svgSize }}>
        <svg
          width={svgSize}
          height={svgSize}
          className="transform -rotate-90"
        >
          <circle
            cx={svgSize / 2}
            cy={svgSize / 2}
            r={radius}
            fill="none"
            stroke="#1e293b"
            strokeWidth={stroke}
          />
          <circle
            cx={svgSize / 2}
            cy={svgSize / 2}
            r={radius}
            fill="none"
            stroke={strokeColor}
            strokeWidth={stroke}
            strokeDasharray={circumference}
            strokeDashoffset={offset}
            strokeLinecap="round"
            style={{
              filter: `drop-shadow(0 0 8px ${glow})`,
              transition: 'stroke-dashoffset 0.5s ease-out',
            }}
          />
        </svg>
        <div className="absolute inset-0 flex flex-col items-center justify-center">
          <span className={`${fontSize} font-bold text-white`}>
            {Math.round(value)}%
          </span>
        </div>
      </div>
      <div className="mt-3 text-center">
        <p className="text-sm font-medium text-white">{label}</p>
        {sublabel && <p className="text-xs text-slate-500">{sublabel}</p>}
      </div>
    </div>
  );
}
