// Gallery states for the popover pattern; sample data only.
// agentui's composition: Trigger, Content (its side, its initial focus), Title, Description.
import { type ViewRef, signal, View } from "nsh";
import { Button, Text, Popover, PopoverDescription, PopoverHeader, PopoverTitle } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  let selected: ViewRef | undefined;
  const chosen = signal(false);
  return (
    <View class="gap-6">
      <Text>{chosen() ? "Selected item activated" : "Choose an item"}</Text>
      <Popover initialFocus={() => selected} trigger={<Button testID="open:focus">Choose item</Button>}>
        <Button>First item</Button>
        <Button
          ref={(ref) => {
            selected = ref;
          }}
          onPress={() => chosen.set(true)}
        >
          Selected item
        </Button>
      </Popover>
      <Section title="Placement">
        <Row>
          {(["top", "bottom", "left", "right"] as const).map((side) => (
            <Popover
              side={side}
              trigger={
                <Button testID={`open:${side}`} variant="outline">
                  {side}
                </Button>
              }
            >
              <PopoverHeader>
                <PopoverTitle>Run details</PopoverTitle>
                <PopoverDescription>Finished using three tools.</PopoverDescription>
              </PopoverHeader>
              <Button size="sm" variant="secondary">
                View details
              </Button>
            </Popover>
          ))}
        </Row>
      </Section>
    </View>
  );
}
export const page: Page = { id: "popover", title: "Popover", group: "ui", render: () => <Demo /> };
