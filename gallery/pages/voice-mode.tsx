// Fictional captions and caller-owned voice transitions; no microphone is opened.
import { signal } from "nsh";
import {
  VoiceMode,
  VoiceModeCaption,
  VoiceModeCaptions,
  VoiceModeControls,
  VoiceModeEnd,
  VoiceModeMute,
  VoiceModeOrb,
  VoiceModeStatus,
  type VoiceModeState,
} from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Demo() {
  const muted = signal(false);
  const state = signal<VoiceModeState>("speaking");
  const ended = signal(false);
  // agentui's composition: the orb, the status, the captions and the buttons are its parts.
  return (
    <Section title="Voice bar and full panel">
      <VoiceMode
        state={state()}
        level={0.6}
        variant="bar"
        muted={muted()}
        onMutedChange={(e) => muted.set(e.value)}
        onInterrupt={() => state.set("listening")}
      >
        <VoiceModeOrb />
        <VoiceModeStatus />
        <VoiceModeCaptions>
          <VoiceModeCaption>The example is ready to review.</VoiceModeCaption>
        </VoiceModeCaptions>
        <VoiceModeControls>
          <VoiceModeMute />
          <VoiceModeEnd onPress={() => ended.set(true)} />
        </VoiceModeControls>
      </VoiceMode>
      <Text>{ended() ? "Ended" : "Active"}</Text>
      <VoiceMode state="thinking" level={0.8}>
        <VoiceModeOrb />
        <VoiceModeStatus />
        <VoiceModeCaptions>
          <VoiceModeCaption speaker="you">Describe the example.</VoiceModeCaption>
          <VoiceModeCaption interim>Checking the details.</VoiceModeCaption>
        </VoiceModeCaptions>
      </VoiceMode>
      <VoiceMode state="connecting" variant="bar">
        <VoiceModeOrb />
        <VoiceModeStatus />
      </VoiceMode>
    </Section>
  );
}
export const page: Page = { id: "voice-mode", title: "Voice Mode", group: "components", render: Demo };
