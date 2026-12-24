// Reactive voice state and callbacks; no audio capture.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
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
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const state = signal<VoiceModeState>("listening"),
    muted = signal(false),
    bar = signal(false),
    interrupted = signal(0),
    ended = signal(0);
  return (
    <Window id="main" title="Voice stories">
      <View class="p-4 gap-4">
        <View class="flex-row flex-wrap gap-2">
          <Each of={["listening", "speaking", "thinking", "connecting"] as VoiceModeState[]}>
            {(name) => <Button onPress={() => state.set(name())}>{name()}</Button>}
          </Each>
          <Button onPress={() => bar.set(!bar())}>Toggle bar</Button>
        </View>
        {/* agentui's composition: the orb, the status, the captions and the buttons are its parts;
            the full panel fills its place (here 420 points). */}
        <View class="h-105">
          <VoiceMode
            testID="voice-panel"
            state={state()}
            level={0.8}
            muted={muted()}
            onMutedChange={(e) => muted.set(e.value)}
            variant={bar() ? "bar" : "full"}
            onInterrupt={() => interrupted.set(interrupted() + 1)}
          >
            <VoiceModeOrb testID="voice-panel:orb" />
            <VoiceModeStatus />
            <VoiceModeCaptions>
              <VoiceModeCaption speaker="you">First line</VoiceModeCaption>
              <VoiceModeCaption speaker="agent">Second line</VoiceModeCaption>
              <VoiceModeCaption speaker="you" interim>
                Latest line
              </VoiceModeCaption>
            </VoiceModeCaptions>
            <VoiceModeControls>
              <VoiceModeMute />
              <VoiceModeEnd onPress={() => ended.set(ended() + 1)} />
            </VoiceModeControls>
          </VoiceMode>
        </View>
        <Text>{`Interrupted: ${interrupted()}`}</Text>
        <Text>{`Ended: ${ended()}`}</Text>
      </View>
    </Window>
  );
});
