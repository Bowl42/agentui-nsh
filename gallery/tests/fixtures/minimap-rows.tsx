// Combines section, mark and error rows so falloff measures the actual navigation order.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationMinimap } from "agentui-nsh";
import { Input } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-8 flex-row gap-8";
const items = [
  { id: "one", label: "Turn 1", sections: ["Summary", "Risks"] },
  { id: "mark", label: "Checkpoint", kind: "mark" as const },
  { id: "failed", label: "Turn 2", kind: "error" as const },
  { id: "last", label: "Turn 3" },
];
mount(() => {
  const active = signal("last"),
    section = signal<number | undefined>(undefined);
  return (
    <Window id="minimap-rows" title="Map rows">
      <View class={rootClass}>
        <ConversationMinimap
          testID="rows"
          items={items}
          activeId={active()}
          activeSection={section()}
          resting="quiet"
          onSelect={(id) => {
            active.set(id);
            section.set(undefined);
          }}
          onSectionSelect={(id, index) => {
            active.set(id);
            section.set(index);
          }}
        />
        <Input testID="outside" accessibilityLabel="Outside" />
      </View>
    </Window>
  );
});
