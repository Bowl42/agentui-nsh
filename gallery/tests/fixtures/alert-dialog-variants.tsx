// Source compact, media and tall description confirmations keep Cancel reachable.
import { mount, View, signal, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogMedia,
  AlertDialogTitle,
  Button,
  Icon,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 items-start" };
mount(() => {
  const mode = signal("");
  let cancel: ViewRef | undefined;
  const close = () => mode.set("");
  return (
    <Window id="main" title="Alert variants" defaultSize={{ width: 800, height: 360 }}>
      <View class={classes.root}>
        {["Small", "With media", "Reset"].map((label) => (
          <Button onPress={() => mode.set(label)}>{label}</Button>
        ))}
        {/* agentui's composition: AlertDialogMedia in the header (the TSX library's media, title,
            description and footer props). */}
        <AlertDialog
          testID="alert"
          open={!!mode()}
          onOpenChange={close}
          size={mode() === "Small" ? "sm" : "default"}
          onOpen={() => cancel?.focus()}
        >
          <AlertDialogHeader>
            <If when={mode() === "With media"}>
              <AlertDialogMedia testID="media">
                <Icon name="Link01" size="xl" />
              </AlertDialogMedia>
            </If>
            <AlertDialogTitle>
              {mode() === "Small"
                ? "Allow the agent to run tools?"
                : mode() === "With media"
                  ? "Connect accessory?"
                  : "Reset the workspace?"}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {mode() === "Reset"
                ? "Every conversation, file and setting goes, and cannot be brought back. ".repeat(24)
                : "Allow this action in the workspace?"}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <Button
              testID="cancel"
              ref={(node) => (cancel = node)}
              focusStyle={{ opacity: 0.75 }}
              variant="outline"
              onPress={close}
            >
              {mode() === "Small" ? "Don't allow" : "Cancel"}
            </Button>
            <Button onPress={close}>Continue</Button>
          </AlertDialogFooter>
        </AlertDialog>
      </View>
    </Window>
  );
});
