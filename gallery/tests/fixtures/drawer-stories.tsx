// Drawer edge placement and independent scrollable notes with a fixed footer.
import { mount, signal, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Drawer, DrawerFooter, DrawerHeader, DrawerTitle, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", body: "h-64", content: "gap-4", panel: "h-96" };
// agentui's swipe directions by edge.
const swipe = { bottom: "down", top: "up", left: "left", right: "right" } as const;
mount(() => {
  const opened = signal(false),
    edge = signal<"top" | "bottom" | "left" | "right">("bottom");
  return (
    <Window id="main" title="Drawer stories" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        {(["top", "bottom", "left", "right"] as const).map((side) => (
          <Button
            testID={`open:${side}`}
            onPress={() => {
              edge.set(side);
              opened.set(true);
            }}
          >
            {side}
          </Button>
        ))}
        {/* agentui's composition: DrawerHeader/DrawerTitle and DrawerFooter (the TSX library's title
            and footer props), `swipeDirection` (its side). */}
        <Drawer
          swipeDirection={swipe[edge()]}
          class={classes.panel}
          open={opened()}
          onOpenChange={(e) => opened.set(e.open)}
        >
          <DrawerHeader>
            <DrawerTitle>Run notes</DrawerTitle>
          </DrawerHeader>
          <Scroll testID="notes" class={classes.body}>
            <View class={classes.content}>
              {Array.from({ length: 30 }, (_, i) => (
                <Text>{`Note ${i + 1}: Changes are saved automatically.`}</Text>
              ))}
            </View>
          </Scroll>
          <DrawerFooter>
            <Button testID="done" onPress={() => opened.set(false)}>
              Done
            </Button>
          </DrawerFooter>
        </Drawer>
      </View>
    </Window>
  );
});
