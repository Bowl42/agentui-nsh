// Exercises the collapsible wrapper with agentui-inspired variants and sample states.
import { signal, View } from "nsh";
import { Collapsible, CollapsibleTrigger, CollapsibleContent, Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Example() {
  const rows = signal(1);
  const open = signal(false);
  return (
    <>
      <Section title="Uncontrolled">
        <Collapsible>
          <CollapsibleTrigger testID="disclosure">Details</CollapsibleTrigger>
          <CollapsibleContent>
            <Text>Hidden details</Text>
          </CollapsibleContent>
        </Collapsible>
      </Section>
      <Section title="Controlled and growing content">
        <Collapsible open={open()} onOpenChange={(e) => open.set(e.open)}>
          <CollapsibleTrigger>{open() ? "Show less" : "Show more"}</CollapsibleTrigger>
          <CollapsibleContent>
            <View class="gap-2">
              <Each of={Array.from({ length: rows() }, (_, i) => i)}>{(i) => <Text>{`Item ${i() + 1}`}</Text>}</Each>
              <Button onPress={() => rows.set(rows() + 1)}>Add item</Button>
            </View>
          </CollapsibleContent>
        </Collapsible>
      </Section>
      <Section title="Open at first">
        <Collapsible defaultOpen>
          <CollapsibleTrigger>Files</CollapsibleTrigger>
          <CollapsibleContent>
            <Text>example.ts</Text>
            <Collapsible>
              <CollapsibleTrigger>src</CollapsibleTrigger>
              <CollapsibleContent>
                <Text>app.ts</Text>
              </CollapsibleContent>
            </Collapsible>
          </CollapsibleContent>
        </Collapsible>
      </Section>
      <Section title="Disabled">
        <Collapsible>
          <CollapsibleTrigger disabled>Unavailable details</CollapsibleTrigger>
          <CollapsibleContent>
            <Text>Unavailable</Text>
          </CollapsibleContent>
        </Collapsible>
      </Section>
    </>
  );
}
export const page: Page = { id: "collapsible", title: "Collapsible", group: "ui", render: () => <Example /> };
