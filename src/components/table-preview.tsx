export type TablePreviewLabels = {
  size: (rows: number, columns: number) => string;
  copy: string;
  copied: string;
  copyFailed: string;
  download: string;
  csv: string;
  markdown: string;
  fullScreen: string;
  close: string;
  empty: string;
};
