export type AttachmentLabels = {
  idle: string;
  uploading: string;
  processing: string;
  error: string;
  done: string;
  progress: (percent: number) => string;
};
