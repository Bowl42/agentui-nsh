// Gallery states for the alert-dialog pattern; sample data only.
import { signal, View } from "nsh";
import {
  Button,
  Text,
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  const opened = signal(false);
  const result = signal("No changes");
  return (
    <View class="gap-6">
      <Button testID="open" class="self-start" variant="outline" onPress={() => opened.set(true)}>
        Open alert dialog
      </Button>
      <Text testID="result">{result()}</Text>
      {/* agentui's composition: a header and a footer (the TSX library's title, description and footer props). */}
      <AlertDialog testID="overlay" open={opened()} onOpenChange={(e) => opened.set(e.open)}>
        <AlertDialogHeader>
          <AlertDialogTitle>Remove item?</AlertDialogTitle>
          <AlertDialogDescription>This action cannot be undone.</AlertDialogDescription>
        </AlertDialogHeader>
        <Text>Sample item in acme.</Text>
        <AlertDialogFooter>
          <Button testID="cancel" variant="outline" onPress={() => opened.set(false)}>
            Cancel
          </Button>
          <Button
            testID="confirm"
            variant="destructive"
            onPress={() => {
              result.set("Confirmed");
              opened.set(false);
            }}
          >
            Remove
          </Button>
        </AlertDialogFooter>
      </AlertDialog>
    </View>
  );
}
export const page: Page = { id: "alert-dialog", title: "Alert dialog", group: "ui", render: () => <Demo /> };
