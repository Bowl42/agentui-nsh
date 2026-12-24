// Exercises separate focus and selection, failed turns and supplied sections.
import { signal } from "nsh";
import { ConversationMinimap } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page } from "../page";
export const page: Page = {
  id: "conversation-minimap",
  title: "Conversation Minimap",
  group: "components",
  render: () => {
    const selected = signal("one");
    const section = signal<number | undefined>(undefined);
    return (
      <>
        <ConversationMinimap
          activeId={selected()}
          activeSection={section()}
          items={[
            { id: "one", label: "First question", reply: "A short reply", sections: ["Summary", "Details"] },
            { id: "two", label: "Second question", kind: "error" },
            { id: "three", label: "Third question", attachments: ["example.txt"] },
          ]}
          onSelect={(id) => {
            selected.set(id);
            section.set(undefined);
          }}
          onSectionSelect={(id, index) => {
            selected.set(id);
            section.set(index);
          }}
        />
        <Text testID="map-choice">{section() === undefined ? selected() : `${selected()}:${section()}`}</Text>
      </>
    );
  },
};
