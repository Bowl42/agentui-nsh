// Gallery states for the sheet pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  const opened = signal(false);
  const edge = signal<"bottom" | "top" | "left" | "right">("bottom");
  return (
    <View class="gap-6">
      <Row>
        {(["bottom", "top", "left", "right"] as const).map((side) => (
          <Button
            testID={`open:${side}`}
            variant="outline"
            onPress={() => {
              edge.set(side);
              opened.set(true);
            }}
          >
            {side}
          </Button>
        ))}
      </Row>
      {/* agentui's composition: SheetHeader, SheetTitle, SheetDescription, SheetFooter (the TSX
          library's title prop). */}
      <Sheet open={opened()} onOpenChange={(e) => opened.set(e.open)} side={edge()}>
        <SheetHeader>
          <SheetTitle>Details</SheetTitle>
          <SheetDescription>Review the sample workspace.</SheetDescription>
        </SheetHeader>
        <SheetFooter>
          <Button testID="close" onPress={() => opened.set(false)}>
            Done
          </Button>
        </SheetFooter>
      </Sheet>
    </View>
  );
}
export const page: Page = { id: "sheet", title: "Sheet", group: "ui", render: () => <Demo /> };
