export type ChartTone = "chart-1" | "chart-2" | "chart-3" | "chart-4" | "chart-5";

export type ChartColor = ChartTone | (string & {});

export type ChartConfig = Record<string, { label: string; color?: ChartColor; tone?: ChartTone }>;
