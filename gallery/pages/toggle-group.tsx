// Gallery states for the toggle-group port; samples are fictional.
import { signal } from "nsh";
import { ToggleGroup, ToggleGroupItem } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "toggle-group",
  title: "Toggle Group",
  group: "ui",
  render: () => {
    const value = signal<string[]>([]);
    const formatting = signal<string[]>([]);
    return (
      <>
        <Section title="Multiple selection">
          <ToggleGroup
            multiple
            accessibilityLabel="Formatting"
            value={formatting()}
            onValueChange={(e) => formatting.set(e.value)}
          >
            <ToggleGroupItem value="bold">Bold</ToggleGroupItem>
            <ToggleGroupItem value="italic">Italic</ToggleGroupItem>
            <ToggleGroupItem value="unavailable" disabled>
              Unavailable
            </ToggleGroupItem>
          </ToggleGroup>
        </Section>
        <Section title="Vertical">
          <ToggleGroup
            orientation="vertical"
            accessibilityLabel="Alignment"
            value={value()}
            onValueChange={(e) => value.set(e.value)}
          >
            <ToggleGroupItem variant="outline" value="left">
              Left
            </ToggleGroupItem>
            <ToggleGroupItem variant="outline" value="right">
              Right
            </ToggleGroupItem>
          </ToggleGroup>
        </Section>
      </>
    );
  },
};
