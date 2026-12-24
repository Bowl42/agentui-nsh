// Overlay story compositions: form focus and nested menus/popovers in a Dialog.
// Popover in agentui's composition: Trigger, Content (its initial focus), Title.
import { mount, signal, View, type ViewRef } from "nsh";
import type { InputRef } from "agentui/native";
import { Window } from "nsh/desktop";
import {
  Button,
  Dialog,
  DialogHeader,
  DialogTitle,
  Popover,
  PopoverTitle,
  DropdownMenu,
  DropdownMenuItem,
  Field,
  FieldLabel,
  Input,
  Text,
  Label,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", form: "gap-4" };
mount(() => {
  const opened = signal(false);
  let first: InputRef | undefined;
  let details: ViewRef | undefined;
  return (
    <Window id="main" title="Nested overlays" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        <Popover initialFocus={() => first} trigger={<Button testID="form">Limits</Button>}>
          <PopoverTitle>Limits</PopoverTitle>
          <View class={classes.form}>
            <Field>
              <Label htmlFor="nested-overlays-max-steps">Max steps</Label>
              <Input
                id="nested-overlays-max-steps"
                testID="steps"
                ref={(r) => (first = r)}
                defaultValue="25"
                focusStyle={{ opacity: 0.75 }}
              />
            </Field>
            <Field>
              <Label htmlFor="nested-overlays-max-tokens">Max tokens</Label>
              <Input
                id="nested-overlays-max-tokens"
                testID="tokens"
                defaultValue="8000"
                focusStyle={{ opacity: 0.75 }}
              />
            </Field>
          </View>
        </Popover>
        <Button testID="dialog" onPress={() => opened.set(true)}>
          Open dialog
        </Button>
        {/* agentui's composition: the title in DialogHeader (the TSX library's title prop). */}
        <Dialog open={opened()} onOpenChange={(e) => opened.set(e.open)}>
          <DialogHeader>
            <DialogTitle>Tool settings</DialogTitle>
          </DialogHeader>
          <View class={classes.form}>
            <Popover
              initialFocus={() => details}
              trigger={
                <Button testID="popover" focusStyle={{ opacity: 0.75 }}>
                  About this tool
                </Button>
              }
            >
              <View ref={(r) => (details = r)} focusable testID="details" focusStyle={{ opacity: 0.75 }}>
                <Text>Web search</Text>
              </View>
            </Popover>
            <DropdownMenu
              trigger={
                <Button testID="menu" focusStyle={{ opacity: 0.75 }}>
                  Actions
                </Button>
              }
            >
              <DropdownMenuItem>Copy</DropdownMenuItem>
            </DropdownMenu>
          </View>
        </Dialog>
      </View>
    </Window>
  );
});
