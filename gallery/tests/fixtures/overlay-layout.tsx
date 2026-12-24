// Shared overlay rows expose caller host insets and move viewer tools above the composer.
import { PhoneMetrics } from "./phone-metrics";
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ViewerOverlay, ViewerFrame } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background", content: "flex-1 bg-muted" };
mount(() => {
  const selected = signal("image");
  const opened = signal(false),
    host = signal(false),
    own = signal(false);
  return (
    <Window id="main" title="Overlay layout">
      <PhoneMetrics />
      <View class={classes.root}>
        <Button onPress={() => opened.set(true)}>Open</Button>
        <Button onPress={() => host.set(!host())}>System row</Button>
        <Button onPress={() => own.set(!own())}>Own row</Button>
        <ViewerOverlay
          open={opened()}
          onOpenChange={(value) => opened.set(value)}
          items={[
            { id: "image", name: "Image" },
            { id: "second", name: "Second" },
            { id: "third", name: "Third" },
          ]}
          selected={selected()}
          onSelect={(value) => selected.set(value)}
          systemRow={host() ? { height: 52, top: 8, start: 80, end: 120 } : undefined}
          composer={<Input testID="message" accessibilityLabel="Message" />}
          onOpenInPanel={() => {}}
        >
          <If when={!own()} else={<Text>Plain image</Text>}>
            <ViewerFrame
              name={`${selected()}.png`}
              facts={["1600 × 900"]}
              details={["PNG"]}
              download={() => {}}
              tools={<Button>Zoom 100%</Button>}
              actions={<Button>Show in library</Button>}
            >
              <View class={classes.content}>
                <Text>Image content</Text>
              </View>
            </ViewerFrame>
          </If>
        </ViewerOverlay>
      </View>
    </Window>
  );
});
