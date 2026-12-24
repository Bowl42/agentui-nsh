// Composes unloaded player states and supplied duration without network or playback dependencies.
import { mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import wide from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const loads = signal("");
  return (
    <Window id="players" title="Player states">
      <Scroll class={rootClass}>
        <MediaGallery
          testID="known"
          items={[{ kind: "audio", status: "done", title: "Acme recording", duration: 3725 }]}
        />
        <MediaGallery
          testID="states"
          items={[
            { kind: "video", status: "pending", elapsed: "12s", width: 1280, height: 720, title: "Acme wide video" },
            {
              kind: "video",
              status: "deferred",
              aspectRatio: 9 / 16,
              duration: 65,
              fileSize: "8.1 MB",
              title: "Acme deferred video",
              onLoadRequest: () => loads.set(loads() + "video "),
            },
            { kind: "audio", status: "pending", elapsed: "3s", title: "Acme pending recording" },
            {
              kind: "audio",
              status: "deferred",
              fileSize: "1.2 MB",
              title: "Acme deferred recording",
              onLoadRequest: () => loads.set(loads() + "audio "),
            },
            { kind: "video", status: "error", title: "Acme missing video" },
          ]}
        />
        <MediaGallery
          testID="mixed"
          items={[
            { src: wide.url, alt: "First mixed image" },
            { kind: "audio", status: "done", title: "Acme mixed recording", duration: 65 },
            { src: wide.url, alt: "Second mixed image" },
          ]}
        />
        <MediaGallery
          testID="translated"
          labels={{
            position: (i, n) => `Picture ${i} from ${n}`,
            previous: "Back image",
            next: "Forward image",
            close: "Dismiss media",
            transcript: "Read transcript",
          }}
          items={[
            { src: wide.url, alt: "First labelled image" },
            { src: wide.url, alt: "Second labelled image" },
            { kind: "audio", status: "done", title: "Acme labelled recording", transcript: "Sample transcript" },
          ]}
        />
        <Text>{`Requested ${loads()}`}</Text>
      </Scroll>
    </Window>
  );
});
