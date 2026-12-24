// Plays bundled generated silence to exercise native audio lifecycle and shared ownership.
import { mount, signal, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery, MediaGalleryProvider, type MediaPlaybackHandle } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import recording from "./acme-silence.wav";
const rootClass = "flex-1 bg-background p-4 gap-4";
const rowClass = "flex-row gap-2";
mount(() => {
  let first: MediaPlaybackHandle | undefined, second: MediaPlaybackHandle | undefined;
  const ended = signal(false),
    time = signal(0);
  return (
    <Window id="media-audio" title="Media playback">
      <Scroll class={rootClass}>
        <MediaGallery
          testID="together"
          items={[
            {
              kind: "audio",
              src: recording,
              title: "First recording",
              description: "Acme sample",
              transcript: "A made-up sample transcript.",
              mediaProps: {
                ref: (h) => (first = h),
                onEnded: () => ended.set(true),
                onTimeUpdate: (e) => time.set(e.currentTime),
              },
            },
            { kind: "audio", src: recording, title: "Second recording", mediaProps: { ref: (h) => (second = h) } },
          ]}
        />
        <View class={rowClass}>
          <Button onPress={() => first?.seek(2)}>Go to 0:02</Button>
          <Button onPress={() => first?.seek(9.8)}>Go near end</Button>
          <Button onPress={() => second?.play()}>Start second</Button>
        </View>
        <Text>{`Position ${Math.floor(time())}`}</Text>
        <If when={ended()}>
          <Text>Ended</Text>
        </If>
        {/* agentui's MediaGalleryProvider: one plays at a time across the galleries in it. */}
        <MediaGalleryProvider>
          <MediaGallery testID="across-one" items={[{ kind: "audio", src: recording, title: "Across first" }]} />
          <MediaGallery testID="across-two" items={[{ kind: "audio", src: recording, title: "Across second" }]} />
        </MediaGalleryProvider>
        <MediaGallery
          testID="failed"
          items={[{ kind: "audio", src: "asset:/missing-recording.wav", title: "Missing recording" }]}
        />
      </Scroll>
    </Window>
  );
});
