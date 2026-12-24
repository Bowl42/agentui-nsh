// Source overlay stories expressed through native focus, labels, edge geometry and cancellation.
import { mount, signal, View } from "nsh";
import type { InputRef } from "agentui/native";
import { Window } from "nsh/desktop";
import {
  Button,
  Dialog,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  Popover,
  Sheet,
  SheetHeader,
  SheetTitle,
  Field,
  FieldLabel,
  Input,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4", field: "gap-2" };
mount(() => {
  const mode = signal("");
  const side = signal<"top" | "bottom" | "left" | "right">("right");
  let input: InputRef | undefined;
  return (
    <Window id="main" title="Overlay stories" defaultSize={{ width: 1100, height: 800 }}>
      <View class={classes.root}>
        <Button testID="dialog-trigger" focusStyle={{ opacity: 0.75 }} onPress={() => mode.set("dialog")}>
          Rename item
        </Button>
        <Button testID="sheet-trigger" focusStyle={{ opacity: 0.75 }} onPress={() => mode.set("sheet")}>
          Settings
        </Button>
        <Button testID="hidden-trigger" onPress={() => mode.set("hidden")}>
          No close button
        </Button>
        <Button testID="label-trigger" onPress={() => mode.set("label")}>
          Custom close label
        </Button>
        {(["top", "bottom", "left", "right"] as const).map((edge) => (
          <Button
            testID={`edge:${edge}`}
            onPress={() => {
              side.set(edge);
              mode.set("sheet");
            }}
          >
            {edge}
          </Button>
        ))}
        {/* agentui's composition (the TSX library's title and description props). */}
        <Dialog open={mode() === "dialog"} onOpenChange={() => mode.set("")} onOpen={() => input?.focus()}>
          <DialogHeader>
            <DialogTitle>Rename item</DialogTitle>
            <DialogDescription>Choose a new name.</DialogDescription>
          </DialogHeader>
          <Field>
            <FieldLabel>Name</FieldLabel>
            <Input
              testID="dialog-input"
              ref={(node) => (input = node)}
              defaultValue="acme"
              focusStyle={{ opacity: 0.75 }}
            />
          </Field>
        </Dialog>
        {/* agentui's composition: SheetHeader and SheetTitle (the TSX library's title prop);
            agentui's `closeLabel` (the TSX library's labels). */}
        <Sheet
          open={mode() === "sheet" || mode() === "hidden" || mode() === "label"}
          onOpenChange={() => mode.set("")}
          side={side()}
          showCloseButton={mode() !== "hidden"}
          closeLabel={mode() === "label" ? "Close settings" : "Close"}
          initialFocus={() => input}
        >
          <SheetHeader>
            <SheetTitle>Settings</SheetTitle>
          </SheetHeader>
          <View testID="sheet-content" class={classes.field}>
            <Text>Settings</Text>
            <Input
              testID="sheet-input"
              accessibilityLabel="Name"
              ref={(node) => (input = node)}
              defaultValue="acme"
              focusStyle={{ opacity: 0.75 }}
            />
            <Popover trigger={<Button testID="inside-sheet">Details</Button>}>
              <Button testID="inner-action">Action</Button>
            </Popover>
          </View>
        </Sheet>
      </View>
    </Window>
  );
});
