// Uses generated silence to verify preloaded metadata and transcript controls at the source column width.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import recording from "./acme-silence.wav";
const rootClass = "flex-1 bg-background p-4 gap-4";
const actionClass = "min-w-11 min-h-11";
mount(() => {
  const downloads = signal(0);
  return (
    <Window id="audio-layout" title="Audio layout">
      <View class={rootClass}>
        <MediaGallery
          testID="audio"
          items={[
            {
              kind: "audio",
              src: recording,
              title: "Acme recording",
              description: "Voice message",
              transcript: "A made-up transcript.",
              actions: (
                <Button class={actionClass} onPress={() => downloads.set(downloads() + 1)}>
                  Download
                </Button>
              ),
            },
          ]}
        />
        <Text>{`Downloads ${downloads()}`}</Text>
      </View>
    </Window>
  );
});
