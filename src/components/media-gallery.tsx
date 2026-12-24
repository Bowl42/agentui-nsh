import { type JSX } from "nsh";

export type MediaState = {
  id?: string;
  src?: string;
  status?: "done" | "pending" | "deferred" | "error";
  elapsed?: string;
  fileSize?: string;
  onLoadRequest?: () => void;
};

export type MediaImage = MediaState & {
  kind?: "image";
  alt: string;
  width?: number;
  height?: number;
  aspectRatio?: number;
  thumbnail?: string;
  placeholder?: string;
  title?: string;
  description?: string;
  end?: JSX.Element;
  actions?: JSX.Element;
};

export type MediaPlaybackHandle = { seek: (seconds: number) => void; play: () => Promise<void>; pause: () => void };

export type MediaPlaybackProps = {
  ref?: (handle: MediaPlaybackHandle) => void;
  /** Native Video playback speed; audio keeps its platform default. */
  rate?: number;
  onEnded?: () => void;
  onTimeUpdate?: (event: { currentTime: number; duration: number }) => void;
};

export type MediaAudio = MediaState & {
  kind: "audio";
  title: string;
  description?: string;
  duration?: number;
  transcript?: string;
  mediaProps?: MediaPlaybackProps;
  actions?: JSX.Element;
};

export type MediaVideo = Omit<MediaAudio, "kind"> & {
  kind: "video";
  width?: number;
  height?: number;
  aspectRatio?: number;
  poster?: string;
};

export type MediaItem = MediaImage | MediaAudio | MediaVideo;

export type MediaGalleryLabels = {
  more: (n: number) => string;
  position: (i: number, n: number) => string;
  previous: string;
  next: string;
  image: string;
  failed: (kind: string) => string;
  pending: string;
  load: (kind: string) => string;
  transcript: string;
  close: string;
  play: string;
  pause: string;
  mute: string;
  unmute: string;
  seek: string;
  copyImage: string;
  openImage: string;
  copied: string;
  copyFailed: string;
};
