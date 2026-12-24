// Keeps overflow and failure labels functional with generated local image and audio samples.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import image from "./acme-wide.png";
import recording from "./acme-silence.wav";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="media-labels" title="Media labels">
    <View class={rootClass}>
      <MediaGallery
        testID="labels"
        max={4}
        labels={{
          more: (n) => `${n} additional`,
          position: (i, n) => `Picture ${i} from ${n}`,
          next: "Forward image",
          previous: "Back image",
          close: "Dismiss media",
          failed: () => "Recording unavailable",
          transcript: "Read transcript",
        }}
        items={[
          ...Array.from({ length: 9 }, (_, i) => ({ src: image.url, alt: `Screenshot ${i + 1}` })),
          { kind: "audio", src: "asset:/missing-recording.wav", title: "Missing recording" },
          { kind: "audio", src: recording, title: "Acme recording", transcript: "A sample transcript." },
        ]}
      />
    </View>
  </Window>
));
