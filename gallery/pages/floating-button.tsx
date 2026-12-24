// Gallery states for floating-button, using made-up sample content.
import { signal } from "nsh";
import { FloatingButton } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { Row, Section, type Page } from "../page";
function Example() {
  const visible = signal(true);
  return (
    <>
      <Section title="Floating actions">
        <Row>
          <FloatingButton icon="ArrowDown02">Jump to end</FloatingButton>
          <FloatingButton icon="ArrowDown02" label="Jump to end" />
          <FloatingButton loading>Loading</FloatingButton>
          <FloatingButton disabled>Disabled</FloatingButton>
        </Row>
      </Section>
      <Section title="Visibility">
        <Row>
          <Button variant="outline" onPress={() => visible.set(!visible())}>
            Toggle visibility
          </Button>
          <FloatingButton visible={visible()} icon="ArrowDown02">
            Jump to end
          </FloatingButton>
        </Row>
      </Section>
    </>
  );
}
export const page: Page = {
  id: "floating-button",
  title: "Floating button",
  group: "components",
  render: () => <Example />,
};
