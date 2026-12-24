import { type VideoProps, type JSX } from "nsh";

import { type ViewerFrameProps } from "./viewer";

import { type ImageMark, type ImageSize } from "./image-editor";

export type MediaImageVersion = { src: string; alt?: string; when?: string; highlight?: string };

export type MediaViewerProps = Omit<ViewerFrameProps, "children"> & {
  src?: string;
  alt?: string;
  kind?: "image" | "video" | "audio";
  width?: number;
  height?: number;
  thumbnail?: string;
  placeholder?: string;
  versions?: readonly MediaImageVersion[];
  when?: string;
  comparing?: boolean;
  onComparingChange?: (value: boolean) => void;
  onMark?: (marks: ImageMark[], size: ImageSize, version: number) => void | Promise<void>;
  markIcon?: JSX.Element;
  marks?: readonly ImageMark[];
  highlight?: string;
  /** Whether the image contains transparency; native Image has no alpha-channel metadata. */
  transparent?: boolean;
  checkered?: boolean;
  poster?: string;
  mediaProps?: Omit<VideoProps, "src" | "children" | "class">;
  duration?: number;
  peaks?: readonly number[];
  transcript?: readonly { start: number; text: string }[];
  onCopyTranscript?: (text: string) => void | Promise<void>;
  error?: string;
  onRetry?: () => void;
  mediaLabels?: {
    failed?: (kind: "image" | "video" | "audio") => string;
    play?: string;
    pause?: string;
    mute?: string;
    unmute?: string;
    seek?: string;
    loop?: string;
    copyTranscript?: string;
    copyImage?: string;
    copied?: string;
    copyFailed?: string;
    zoomIn?: string;
    zoomOut?: string;
    fit?: string;
    compare?: string;
    versions?: string;
    original?: string;
    version?: (index: number) => string;
  };
};
