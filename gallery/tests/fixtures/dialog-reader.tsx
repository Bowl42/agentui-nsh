// Source reader dialog: focusable notes, aligned title close and scrolling phone header.
import { mount, signal, View, Scroll, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle, Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-4", notes: "h-64 gap-4 focus-visible:opacity-75", lines: "gap-4" };
mount(() => {
  const mode = signal("");
  let notes: ViewRef | undefined;
  return (
    <Window id="main" title="Dialog reader" defaultSize={{ width: 700, height: 600 }}>
      <View class={classes.root}>
        <Button onPress={() => mode.set("notes")}>Release notes</Button>
        <Button onPress={() => mode.set("terms")}>Terms</Button>
        {/* agentui's composition (the TSX library's title, description and footer props). */}
        <Dialog
          testID="reader"
          open={mode() !== ""}
          onOpenChange={() => mode.set("")}
          onOpen={() => {
            if (mode() === "notes") notes?.focus();
          }}
        >
          <DialogHeader>
            <DialogTitle>
              {mode() === "notes" ? "Release notes" : "Terms of use with a longer title that wraps onto another line"}
            </DialogTitle>
            <DialogDescription>Read before continuing.</DialogDescription>
          </DialogHeader>
          <If
            when={mode() === "notes"}
            else={
              <View class={classes.lines}>
                {Array.from({ length: 40 }, (_, i) => (
                  <Text>{`Clause ${i + 1}: Review the workspace settings.`}</Text>
                ))}
              </View>
            }
          >
            <Scroll
              ref={(node) => (notes = node)}
              role="region"
              accessibilityLabel="Notes"
              focusable
              focusStyle={{ opacity: 0.75 }}
              class={classes.notes}
            >
              <View class={classes.lines}>
                {Array.from({ length: 20 }, (_, i) => (
                  <Text>{`Step ${i + 1}: Review the output.`}</Text>
                ))}
              </View>
            </Scroll>
          </If>
          <DialogFooter>
            <Button variant="outline">Later</Button>
            <Button>Accept</Button>
          </DialogFooter>
        </Dialog>
      </View>
    </Window>
  );
});
