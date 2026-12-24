// Demonstrates the native toolbar helper used by selection actions and composer tools.
// Keeps compact action spacing; keyboard navigation belongs to nsh/base Toolbar.
import { signal } from "nsh";
import { Button, Text, Toolbar } from "agentui-nsh/ui";
import { type Page, Section } from "../page";

export const page: Page = {
  id: "toolbar",
  title: "Toolbar",
  group: "ui",
  render: () => {
    const result = signal("Choose an action");
    return (
      <>
        <Section title="Selection actions">
          <Toolbar accessibilityLabel="Selection actions">
            <Button variant="ghost" onPress={() => result.set("Quote selected")}>
              Quote
            </Button>
            <Button variant="ghost" onPress={() => result.set("Explain selected")}>
              Explain
            </Button>
            <Button variant="ghost" disabled>
              Unavailable
            </Button>
          </Toolbar>
          <Text>{result()}</Text>
        </Section>
        <Section title="Disabled toolbar">
          <Toolbar accessibilityLabel="Unavailable actions" disabled>
            <Button variant="ghost">Quote</Button>
            <Button variant="ghost">Explain</Button>
          </Toolbar>
        </Section>
      </>
    );
  },
};
