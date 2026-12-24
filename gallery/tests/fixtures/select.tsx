// Source Select stories: grouped choices, disabled entries, field association and dialog nesting.
// agentui's idiom: a Label names the select (htmlFor and the select's id).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Select,
  Field,
  Label,
  FieldDescription,
  Dialog,
  DialogHeader,
  DialogTitle,
  Button,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4" };
const items = [
  { value: "basic", title: "Basic", group: "Models" },
  { value: "old", title: "Unavailable", disabled: true, group: "Models" },
  { value: "pro", title: "Pro", group: "Models" },
];
mount(() => {
  const value = signal("");
  const opened = signal(false);
  return (
    <Window id="main" title="Select stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <Field>
          <Label htmlFor="model">Model</Label>
          <Select
            id="model"
            testID="select"
            items={items}
            placeholder="Select a model"
            value={value()}
            onChange={(e) => value.set(e.value ?? "")}
          />
          <FieldDescription>Used for new messages.</FieldDescription>
        </Field>
        <Text>{`Selected: ${value()}`}</Text>
        <Select items={items} disabled accessibilityLabel="Disabled model" />
        <Button testID="open-dialog" onPress={() => opened.set(true)}>
          Change model
        </Button>
        {/* agentui's composition: the title in DialogHeader (the TSX library's title prop). */}
        <Dialog open={opened()} onOpenChange={() => opened.set(false)}>
          <DialogHeader>
            <DialogTitle>Change model</DialogTitle>
          </DialogHeader>
          <Select
            testID="nested-select"
            items={items}
            accessibilityLabel="Nested model"
            onChange={(e) => value.set(e.value ?? "")}
          />
        </Dialog>
      </View>
    </Window>
  );
});
