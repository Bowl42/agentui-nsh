// Independent native scroll axes and max-height regions, including keyboard focus.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ScrollArea, Text } from "agentui-nsh/ui";
const classes = {
  root: "p-6 gap-4",
  row: "flex-row items-start gap-6",
  vertical: "h-72 w-48",
  horizontal: "w-96 h-32",
  wide: "flex-row w-max gap-4",
  tile: "w-32 h-24 bg-muted",
  max: "max-h-48 w-48",
  content: "gap-2 p-4",
};
mount(() => {
  const v = signal(0),
    h = signal(0),
    m = signal(0);
  return (
    <Window id="main" title="Scroll area stories" defaultSize={{ width: 750, height: 750 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          <ScrollArea
            testID="vertical"
            focusable
            focusStyle={{ opacity: 0.75 }}
            class={classes.vertical}
            onScroll={(e) => v.set(Math.round(e.offset.y))}
          >
            {Array.from({ length: 50 }, (_, i) => (
              <Text>{`Run ${i + 1}`}</Text>
            ))}
          </ScrollArea>
          <View>
            <Text>Vertical: {v()}</Text>
            <Text>Horizontal: {h()}</Text>
            <Text>Maximum: {m()}</Text>
          </View>
        </View>
        <ScrollArea
          testID="horizontal"
          horizontal
          focusable
          focusStyle={{ opacity: 0.75 }}
          class={classes.horizontal}
          onScroll={(e) => h.set(Math.round(e.offset.x))}
        >
          <View class={classes.wide}>
            {["acme", "example", "local", "custom", "test"].map((name) => (
              <View class={classes.tile}>
                <Text>{name}</Text>
              </View>
            ))}
          </View>
        </ScrollArea>
        <View class={classes.row}>
          <ScrollArea testID="short" class={classes.max}>
            <View class={classes.content}>
              <Text>Short content</Text>
            </View>
          </ScrollArea>
          <ScrollArea testID="maximum" class={classes.max} onScroll={(e) => m.set(Math.round(e.offset.y))}>
            <View class={classes.content}>
              {Array.from({ length: 50 }, (_, i) => (
                <Text>{`Entry ${i + 1}`}</Text>
              ))}
            </View>
          </ScrollArea>
        </View>
      </View>
    </Window>
  );
});
