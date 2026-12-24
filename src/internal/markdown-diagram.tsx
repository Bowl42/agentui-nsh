export type DiagramRenderer = (
  code: string,
  theme: { appearance: "light" | "dark"; foreground: string; background: string; border: string },
) => Promise<{ svg: string; width: number; height: number }>;

export type DiagramLabels = { diagram: string; showCode: string; diagramFailed: string };
