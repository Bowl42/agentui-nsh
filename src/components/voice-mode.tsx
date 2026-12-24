import { type JSX } from "nsh";

export type VoiceModeState = "connecting" | "listening" | "thinking" | "speaking";

export type VoiceModeLabels = {
  connecting: string;
  listening: string;
  thinking: string;
  speaking: string;
  muted: string;
  mute: string;
  end: string;
  interrupt: string;
  captions: string;
};

export type VoiceModeCaptionEntry = { speaker: "you" | "agent"; text: string; interim?: boolean };

export declare function VoiceMode(props: {
  state: VoiceModeState;
  level?: number;
  muted?: boolean;
  onMutedChange?: (value: boolean) => void;
  onInterrupt?: () => void;
  onEnd?: () => void;
  variant?: "full" | "bar";
  captions?: VoiceModeCaptionEntry[];
  labels?: Partial<VoiceModeLabels>;
  children?: JSX.Element;
  class?: string;
  /** Stable root and orb identifiers for host automation. */
  testID?: string;
}): import("nsh").JSX.Element;
