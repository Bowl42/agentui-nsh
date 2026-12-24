// Gallery states for the tooltip pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, Tooltip } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  return (
    <View class="gap-6">
      <Section title="Hints">
        <Row>
          <Button testID="hint" variant="outline" tooltip={<Tooltip testID="tooltip">Copy the response</Tooltip>}>
            Hover for hint
          </Button>
          <Button variant="outline" tooltip={<Tooltip disabled>Not shown</Tooltip>}>
            Disabled hint
          </Button>
        </Row>
      </Section>
    </View>
  );
}
export const page: Page = { id: "tooltip", title: "Tooltip", group: "ui", render: () => <Demo /> };
