// Composes minimap with translated navigation names and caller-supplied overflow state.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationMinimap } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
const items = [
  { id: "one", label: "Turn 1" },
  { id: "two", label: "Turn 2", kind: "error" as const },
];
mount(() => (
  <Window id="map-labels" title="Map labels">
    <View class={rootClass}>
      <ConversationMinimap
        testID="map"
        items={items}
        activeId="two"
        labels={{ title: "Turn navigation", previous: "Earlier turn", next: "Later turn", failed: "Unsuccessful" }}
      />
      <ConversationMinimap testID="fits" items={items} scrollable={false} />
    </View>
  </Window>
));
