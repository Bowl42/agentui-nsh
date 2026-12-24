// Gallery states for the dialog pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  const opened = signal(false);
  const size = signal<"default" | "wide" | "full">("default");
  const tall = signal(false);
  const result = signal("No changes");
  return (
    <View class="gap-6">
      <Button testID="open" class="self-start" variant="outline" onPress={() => opened.set(true)}>
        Open dialog
      </Button>
      <Row>
        {(["default", "wide", "full"] as const).map((value) => (
          <Button
            testID={`open:${value}`}
            onPress={() => {
              size.set(value);
              tall.set(true);
              opened.set(true);
            }}
          >
            {value}
          </Button>
        ))}
      </Row>
      <Text testID="result">{result()}</Text>
      {/* agentui's composition: a header, the content, a footer (the TSX library's title, description
          and footer props); agentui's `closeLabel`. */}
      <Dialog
        size={size()}
        closeLabel="Close details"
        testID="overlay"
        open={opened()}
        onOpenChange={(e) => opened.set(e.open)}
      >
        <DialogHeader>
          <DialogTitle>Edit details</DialogTitle>
          <DialogDescription>Review the details before saving.</DialogDescription>
        </DialogHeader>
        <View class="gap-4">
          <Text>Sample item in acme.</Text>
          <If when={tall()}>
            {Array.from({ length: 50 }, (_, index) => (
              <Text>Sample detail {index + 1}</Text>
            ))}
          </If>
        </View>
        <DialogFooter>
          <Button testID="cancel" variant="outline" onPress={() => opened.set(false)}>
            Cancel
          </Button>
          <Button
            testID="confirm"
            variant="default"
            onPress={() => {
              result.set("Confirmed");
              opened.set(false);
            }}
          >
            Save
          </Button>
        </DialogFooter>
      </Dialog>
    </View>
  );
}
export const page: Page = { id: "dialog", title: "Dialog", group: "ui", render: () => <Demo /> };
