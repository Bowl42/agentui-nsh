// Gallery shows the native viewer overlay and its supported interaction states.
import { View, signal } from "nsh";
import { ViewerOverlay, ViewerFrame } from "agentui-nsh";
import { Button, Text, Input } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
export const page: Page = {
  id: "viewer-overlay",
  title: "Viewer overlay",
  group: "components",
  render: () => {
    const opened = signal(false);
    const message = signal("");
    const selected = signal("first");
    return (
      <View class={frame}>
        <Button onPress={() => opened.set(true)}>Open preview</Button>
        <Text>{message()}</Text>
        <ViewerOverlay
          open={opened()}
          onOpenChange={(value) => opened.set(value)}
          items={[
            { id: "first", name: "app.ts" },
            { id: "second", name: "usage.csv" },
          ]}
          selected={selected()}
          onSelect={(value) => selected.set(value)}
          onOpenInPanel={(id) => message.set(`Panel ${id}`)}
          composer={
            <Input
              accessibilityLabel="Message"
              testID="overlay-message"
              onSubmit={() => message.set("Message submitted")}
            />
          }
        >
          <ViewerFrame
            name={selected() === "first" ? "app.ts" : "usage.csv"}
            facts={["Preview"]}
            download={() => message.set("Download requested")}
          >
            <Text>{selected() === "first" ? "First preview" : "Second preview"}</Text>
          </ViewerFrame>
        </ViewerOverlay>
      </View>
    );
  },
};
