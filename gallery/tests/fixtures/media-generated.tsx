// Keeps generated image metadata and native per-card actions beside an in-progress portrait.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
import wide from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
const actionClass = "min-w-11 min-h-11";
mount(() => {
  const edits = signal(0);
  return (
    <Window id="generated" title="Generated media">
      <View class={rootClass}>
        <MediaGallery
          testID="generated"
          layout="flow"
          items={[
            {
              src: wide.url,
              width: 1536,
              height: 1024,
              alt: "Acme landscape",
              title: "Acme image model",
              description: "3:2 · 2K",
              end: <Text>Sample cost</Text>,
              actions: (
                <Button class={actionClass} onPress={() => edits.set(edits() + 1)}>
                  Edit
                </Button>
              ),
            },
            {
              status: "pending",
              width: 1024,
              height: 1536,
              alt: "Acme portrait",
              elapsed: "8s",
              actions: <Button>Edit pending</Button>,
            },
          ]}
        />
        <Text>{`Edits ${edits()}`}</Text>
      </View>
    </Window>
  );
});
