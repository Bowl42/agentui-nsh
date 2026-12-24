// AlertDialog keyboard cancellation, nested confirmation and phone layout stories.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Dialog,
  DialogHeader,
  DialogTitle,
  Button,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
mount(() => {
  const mode = signal("");
  const outer = signal(false);
  let cancel: ViewRef | undefined;
  const close = () => mode.set("");
  return (
    <Window id="main" title="Alert stories" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        <Button testID="trigger" focusStyle={{ opacity: 0.75 }} onPress={() => mode.set("default")}>
          Clear history
        </Button>
        <Button testID="outer-trigger" onPress={() => outer.set(true)}>
          Workspace settings
        </Button>
        {/* agentui's composition (the TSX library's title, description and footer props). */}
        <Dialog open={outer()} onOpenChange={(e) => outer.set(e.open)}>
          <DialogHeader>
            <DialogTitle>Workspace settings</DialogTitle>
          </DialogHeader>
          <Button testID="inner-trigger" focusStyle={{ opacity: 0.75 }} onPress={() => mode.set("nested")}>
            Reset workspace
          </Button>
          <AlertDialog testID="nested" open={mode() === "nested"} onOpenChange={close} onOpen={() => cancel?.focus()}>
            <AlertDialogHeader>
              <AlertDialogTitle>Reset workspace?</AlertDialogTitle>
            </AlertDialogHeader>
            <Text>All settings return to their defaults.</Text>
            <AlertDialogFooter>
              <Button ref={(r) => (cancel = r)} testID="nested-cancel" focusStyle={{ opacity: 0.75 }} onPress={close}>
                Cancel
              </Button>
              <Button onPress={close}>Reset</Button>
            </AlertDialogFooter>
          </AlertDialog>
        </Dialog>
        <AlertDialog testID="alert" open={mode() === "default"} onOpenChange={close} onOpen={() => cancel?.focus()}>
          <AlertDialogHeader>
            <AlertDialogTitle>Clear history?</AlertDialogTitle>
            <AlertDialogDescription>Every conversation in this workspace will be deleted.</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <Button
              ref={(r) => (cancel = r)}
              testID="cancel"
              variant="outline"
              focusStyle={{ opacity: 0.75 }}
              onPress={close}
            >
              Cancel
            </Button>
            <Button testID="continue" onPress={close}>
              Continue
            </Button>
          </AlertDialogFooter>
        </AlertDialog>
      </View>
    </Window>
  );
});
