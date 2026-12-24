// Exercises automatic Markdown discovery alongside explicit geometry, pill navigation and the short-answer gate.
import { signal, View } from "nsh";
import { Markdown, MessageOutline } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const composedClass = "h-96";
const answer = ["Summary", "Performance", "Upgrade"]
  .map((title) => `## ${title}\n\n${"Acme release notes explain the sample changes.\n\n".repeat(12)}`)
  .join("\n");
const headings = [
  { id: "summary", text: "Summary" },
  { id: "details", text: "Details", sub: true },
  { id: "next", text: "Next steps" },
];
export const page: Page = {
  id: "message-outline",
  title: "Message Outline",
  group: "components",
  render: () => {
    const selected = signal("summary");
    const props = { headings, screens: 4, onSelect: selected.set };
    return (
      <>
        <Section title="Automatic Markdown outline">
          <View class={composedClass}>
            <MessageOutline>
              <Markdown>{answer}</Markdown>
            </MessageOutline>
          </View>
        </Section>
        <Section title="Beside">
          <MessageOutline
            {...props}
            testID="outline-explicit"
            active={headings.findIndex((h) => h.id === selected())}
            progress={40}
            below={2}
            onEnd={() => selected.set("end")}
          />
        </Section>
        <Section title="Pill">
          <MessageOutline {...props} side="pill" />
        </Section>
        <Section title="Short">
          <MessageOutline {...props} testID="outline-short" screens={1} />
        </Section>
        <Text testID="outline-choice">{selected()}</Text>
      </>
    );
  },
};
