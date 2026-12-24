// Gallery states for the drawer pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, Drawer, DrawerHeader, DrawerTitle } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const classes = { root: "gap-6", body: "gap-2 px-4 pb-4" };
// agentui's swipe directions by edge.
const swipe = { bottom: "down", top: "up", left: "left", right: "right" } as const;
function Demo() {
  const opened = signal(false);
  const edge = signal<"bottom" | "top" | "left" | "right">("bottom");
  return (
    <View class={classes.root}>
      <Row>
        {(["bottom", "top", "left", "right"] as const).map((side) => (
          <Button
            testID={`open:${side}`}
            variant="outline"
            onPress={() => {
              edge.set(side);
              opened.set(true);
            }}
          >
            {side}
          </Button>
        ))}
      </Row>
      {/* agentui's composition: DrawerHeader and DrawerTitle (the TSX library's title prop),
          `swipeDirection` (its side), `snapPoints` (its detents) and the swipe handle. */}
      <Drawer
        swipeDirection={swipe[edge()]}
        open={opened()}
        onOpenChange={(e) => opened.set(e.open)}
        snapPoints={edge() === "bottom" ? [0.5, 1] : []}
        showSwipeHandle={edge() !== "top"}
      >
        <DrawerHeader>
          <DrawerTitle>Details</DrawerTitle>
        </DrawerHeader>
        <View class={classes.body}>
          <Text tone="muted">Review the sample workspace.</Text>
          <Button testID="close" onPress={() => opened.set(false)}>
            Done
          </Button>
        </View>
      </Drawer>
    </View>
  );
}
export const page: Page = { id: "drawer", title: "Drawer", group: "ui", render: () => <Demo /> };
