// Dialog reader constraints: maximum width, a host system row and short-phone actions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Dialog, DialogFooter, DialogHeader, DialogTitle, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
mount(() => {
  const mode = signal("");
  return (
    <Window id="main" title="Dialog constraints" defaultSize={{ width: 1100, height: 800 }}>
      <View class={classes.root}>
        {["system", "capped", "short"].map((name) => (
          <Button testID={name} onPress={() => mode.set(name)}>
            {name}
          </Button>
        ))}
        {/* agentui's composition (the TSX library's title and footer props); a width cap is a class on
            the popup, as agentui's `className` (the TSX library's `maxWidth`). The TSX library's
            `systemTop` is port-only: agentui reads the host's titlebar from CSS variables. */}
        <Dialog
          testID="dialog"
          open={mode() !== ""}
          onOpenChange={() => mode.set("")}
          size={mode() === "short" ? "default" : "full"}
          class={mode() === "capped" ? "max-w-[768px]" : undefined}
        >
          <DialogHeader>
            <DialogTitle>Release notes</DialogTitle>
          </DialogHeader>
          <Text>A reader over the app.</Text>
          <DialogFooter>
            <Button testID="later" variant="outline" onPress={() => mode.set("")}>
              Later
            </Button>
            <Button testID="accept" onPress={() => mode.set("")}>
              Accept
            </Button>
          </DialogFooter>
        </Dialog>
      </View>
    </Window>
  );
});
