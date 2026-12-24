// Gallery states for the hover-card pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, HoverCard } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  return (
    <View class="gap-6">
      <Section title="Preview">
        <HoverCard
          trigger={
            <Button testID="hover-card-trigger" variant="link">
              acme
            </Button>
          }
        >
          <Text weight="medium">acme</Text>
          <Text tone="muted">A sample workspace for shared projects.</Text>
        </HoverCard>
      </Section>
    </View>
  );
}
export const page: Page = { id: "hover-card", title: "Hover card", group: "ui", render: () => <Demo /> };
