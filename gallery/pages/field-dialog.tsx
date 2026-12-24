// Demonstrates native FieldDialog saving, cancellation, and empty-name validation.
import { signal, View } from "nsh";
import type { InputRef } from "agentui/native";
import { FieldDialog } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { root: "gap-4" };
const labels = { title: "Rename conversation", open: "Rename", name: "Name", original: "Release notes" };
export function FieldDialogDemo() {
  const open = signal(false);
  const saved = signal(labels.original);
  const draft = signal(labels.original);
  let field: InputRef | undefined;
  return (
    <View class={classes.root}>
      <Button
        testID="rename"
        onPress={() => {
          draft.set(saved());
          open.set(true);
        }}
      >
        {labels.open}
      </Button>
      <Text testID="saved">{saved()}</Text>
      <FieldDialog
        open={open()}
        onOpenChange={open.set}
        title={labels.title}
        canSave={!!draft().trim()}
        initialFocus={() => field}
        onSave={() => {
          saved.set(draft());
          open.set(false);
        }}
      >
        {(submit) => (
          <Input
            ref={(ref) => {
              field = ref;
            }}
            testID="name"
            accessibilityLabel={labels.name}
            value={draft()}
            onValueChange={(event) => draft.set(event.value)}
            onSubmit={submit}
          />
        )}
      </FieldDialog>
    </View>
  );
}
export const page: Page = {
  id: "field-dialog",
  title: "Field Dialog",
  group: "components",
  render: () => <FieldDialogDemo />,
};
