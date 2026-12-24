// Exercises the scroll-area wrapper with agentui-inspired variants and sample states.
import { View } from "nsh";
import { ScrollArea, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "scroll-area",
  title: "Scroll area",
  group: "ui",
  render: () => (
    <>
      <Section title="Vertical">
        <ScrollArea class="h-48 w-64" contentClass="gap-2 p-3">
          {Array.from({ length: 30 }, (_, i) => (
            <Text>{`Example item ${i + 1}`}</Text>
          ))}
        </ScrollArea>
      </Section>
      <Section title="Horizontal">
        <ScrollArea horizontal class="w-80 h-32" contentClass="flex-row gap-4 p-3">
          {["acme", "example", "app", "sample"].map((name) => (
            <View class="w-40 justify-center">
              <Text>{name}</Text>
            </View>
          ))}
        </ScrollArea>
      </Section>
      <Section title="Empty">
        <ScrollArea class="h-24 w-64">
          <Text tone="muted">No items</Text>
        </ScrollArea>
      </Section>
    </>
  ),
};
