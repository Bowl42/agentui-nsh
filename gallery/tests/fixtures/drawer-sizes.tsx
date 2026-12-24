// Source drawer size limits retain a scrolling body and reachable footer above safe areas.
import { mount, signal, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Drawer, DrawerFooter, DrawerHeader, DrawerTitle, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", body: "min-h-0 shrink", rows: "gap-2", focus: "focus-visible:opacity-75" };
mount(() => {
  const opened = signal(false),
    nested = signal(false),
    size = signal<"default" | "tall" | "full">("default");
  return (
    <Window id="main" title="Drawer sizes" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        {(["default", "tall", "full"] as const).map((value) => (
          <Button
            onPress={() => {
              size.set(value);
              opened.set(true);
            }}
          >
            {value}
          </Button>
        ))}
        {/* agentui's composition: DrawerHeader/DrawerTitle and DrawerFooter (the TSX library's title
            and footer props), the swipe handle shown (`showSwipeHandle`). */}
        <Drawer testID="drawer" size={size()} showSwipeHandle open={opened()} onOpenChange={(e) => opened.set(e.open)}>
          <DrawerHeader>
            <DrawerTitle>Choose a model</DrawerTitle>
          </DrawerHeader>
          <Text>Choose a model</Text>
          <Scroll testID="models" class={classes.body}>
            <View class={classes.rows}>
              {Array.from({ length: size() === "full" ? 2 : 60 }, (_, i) => (
                <Button variant="ghost">{`Model ${i + 1}`}</Button>
              ))}
            </View>
          </Scroll>
          <Button class={classes.focus} onPress={() => nested.set(true)}>
            Open nested drawer
          </Button>
          <Drawer open={nested()} onOpenChange={(e) => nested.set(e.open)}>
            <DrawerHeader>
              <DrawerTitle>Nested drawer</DrawerTitle>
            </DrawerHeader>
            <Text>Parent selection stays mounted.</Text>
          </Drawer>
          <DrawerFooter>
            <Button onPress={() => opened.set(false)}>Use it</Button>
            <Button variant="outline" onPress={() => opened.set(false)}>
              Cancel
            </Button>
          </DrawerFooter>
        </Drawer>
      </View>
    </Window>
  );
});
