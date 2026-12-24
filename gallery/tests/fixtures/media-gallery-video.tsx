// Generated local clip verifies gallery video controls and caller progress callbacks without networking.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { playbackSource } from "./playback-source";
const rootClass = "flex-1 bg-background p-4";
mount(() => {
  const events = signal(0),
    downloads = signal(0);
  return (
    <Window id="main" title="Gallery video">
      <View class={rootClass}>
        <MediaGallery
          testID="gallery"
          items={[
            {
              kind: "video",
              src: playbackSource,
              title: "demo.mp4",
              description: "Screen recording",
              width: 1280,
              height: 720,
              mediaProps: { rate: 1, onTimeUpdate: () => events.set(events() + 1) },
              actions: (
                <Button class="min-w-11 min-h-11" onPress={() => downloads.set(downloads() + 1)}>
                  Download
                </Button>
              ),
            },
          ]}
        />
        <Text>{`Progress events: ${events()}`}</Text>
        <Text>{`Downloads: ${downloads()}`}</Text>
      </View>
    </Window>
  );
});
