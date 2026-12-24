// Presents caller-owned minimap selection and source preview text in both rail directions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationMinimap } from "agentui-nsh";
import { Input, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-8 gap-8 flex-row";
const items = Array.from({ length: 7 }, (_, i) => ({
  id: `turn-${i}`,
  label: `Turn ${i}\nConsider the details`,
  reply: "The notes are ready; the screenshot shows the new map.",
  attachments: ["release-notes.md", "screenshot.png"],
}));
mount(() => {
  const active = signal("turn-6");
  return (
    <Window id="minimap-geometry" title="Conversation map">
      <View class={rootClass}>
        <ConversationMinimap testID="end" items={items} activeId={active()} onSelect={(id) => active.set(id)} />
        <ConversationMinimap testID="start" side="start" items={items} activeId={active()} />
        <ConversationMinimap testID="quiet" resting="quiet" items={items} activeId={active()} />
        <View>
          <Input testID="outside" accessibilityLabel="Outside" />
          <Text>{`Selected ${active()}`}</Text>
        </View>
      </View>
    </Window>
  );
});
