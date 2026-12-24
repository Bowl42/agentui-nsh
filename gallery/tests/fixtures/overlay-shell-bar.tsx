// A caller-owned shell bar reserves bottom space independently of the device safe area.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ViewerOverlay } from "agentui-nsh";
import { Button, Input } from "agentui-nsh/ui";
import { PhoneMetrics } from "./phone-metrics";
const rootClass = "flex-1 bg-background";
mount(() => {
  const opened = signal(false),
    inset = signal(40);
  return (
    <Window id="main" title="Overlay shell bar">
      <View class={rootClass}>
        <Button onPress={() => opened.set(true)}>Open</Button>
        <ViewerOverlay
          open={opened()}
          onOpenChange={opened.set}
          bottomInset={inset()}
          items={[{ id: "image", name: "Image" }]}
          selected="image"
          onSelect={() => {}}
          composer={<Input testID="message" accessibilityLabel="Message" />}
        >
          <PhoneMetrics />
          <Button onPress={() => inset.set(80)}>Taller shell bar</Button>
          <Button onPress={() => inset.set(0)}>Remove shell bar</Button>
        </ViewerOverlay>
      </View>
    </Window>
  );
});
