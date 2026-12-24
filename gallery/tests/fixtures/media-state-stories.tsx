// Composes source generation and deferred-media states without remote assets or playback.
import { mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
import wide from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const loads = signal(0),
    edits = signal(0);
  return (
    <Window id="media-states" title="Media states">
      <Scroll class={rootClass}>
        <MediaGallery
          testID="pending"
          items={[
            {
              status: "pending",
              alt: "Acme landscape",
              elapsed: "12s",
              aspectRatio: 1,
              actions: <Button onPress={() => edits.set(edits() + 1)}>Edit pending</Button>,
            },
          ]}
        />
        <MediaGallery
          testID="deferred"
          items={[
            {
              status: "deferred",
              alt: "Acme deferred",
              width: 1600,
              height: 900,
              fileSize: "2.4 MB",
              onLoadRequest: () => loads.set(loads() + 1),
            },
          ]}
        />
        <MediaGallery
          testID="mixed-deferred"
          items={[
            { src: wide.url, alt: "Ready image", width: 160, height: 90 },
            {
              status: "deferred",
              alt: "Deferred image",
              fileSize: "8.1 MB",
              onLoadRequest: () => loads.set(loads() + 1),
            },
            { status: "pending", alt: "Pending image" },
          ]}
        />
        <MediaGallery
          testID="generation-error"
          items={[
            {
              status: "error",
              alt: "Acme failed landscape",
              width: 1536,
              height: 1024,
              actions: <Button>Edit failed</Button>,
            },
          ]}
        />
        <MediaGallery
          testID="generated"
          layout="flow"
          items={[
            {
              src: wide.url,
              alt: "Generated sample",
              title: "Acme image model",
              description: "16:9",
              end: <Text>Sample cost</Text>,
              actions: <Button onPress={() => edits.set(edits() + 1)}>Edit image</Button>,
            },
            {
              status: "pending",
              alt: "Generating second sample",
              elapsed: "8s",
              width: 1024,
              height: 1536,
              actions: <Button>Edit second</Button>,
            },
          ]}
        />
        <Text>{`Loads ${loads()}; edits ${edits()}`}</Text>
      </Scroll>
    </Window>
  );
});
