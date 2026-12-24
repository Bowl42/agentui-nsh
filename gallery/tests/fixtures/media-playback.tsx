// Caller-fed playback verifies native metadata, seeking, error labels and transcript callbacks.
import { mount, View, signal, type VideoRef } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { playbackSource } from "./playback-source";
mount(() => {
  const mode = signal("video"),
    loaded = signal(0),
    copied = signal("");
  let ref: VideoRef | undefined;
  return (
    <Window id="main" title="Playback">
      <View class="flex-1">
        <View class="flex-row">
          <Each of={["video", "audio", "failed", "labels", "copy-failed"]}>
            {(m) => <Button onPress={() => mode.set(m())}>{m()}</Button>}
          </Each>
          <Button onPress={() => ref?.seek(24)}>Go to 0:24</Button>
        </View>
        <MediaViewer
          duration={48}
          peaks={Array.from({ length: 96 }, (_, i) => 0.2 + (i % 7) / 10)}
          name="demo.mp4"
          kind={mode() === "labels" ? "image" : mode() === "video" ? "video" : "audio"}
          src={mode() === "failed" || mode() === "labels" ? "data:audio/wav;base64,AAAA" : playbackSource}
          details={["MP4", "8.1 MB"]}
          transcript={[
            { start: 0, text: "First line" },
            { start: 9, text: "A queued message" },
            { start: 24, text: "Final section" },
          ]}
          onCopyTranscript={(text) => {
            if (mode() === "copy-failed") throw new Error("Clipboard unavailable");
            copied.set(text);
          }}
          mediaLabels={{
            failed: (kind) =>
              mode() === "labels"
                ? "Image unavailable"
                : kind === "audio"
                  ? "This recording cannot be played"
                  : "This video cannot be played",
          }}
          mediaProps={{
            ref: (r) => {
              ref = r;
            },
            onLoad: (e) => loaded.set(e.duration),
          }}
        />
        <Text testID="loaded">{String(loaded())}</Text>
        <Text testID="copied-text">{copied()}</Text>
      </View>
    </Window>
  );
});
