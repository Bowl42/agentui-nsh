// A native measured pane supplies CoverPage's window-relative container rectangle.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CoverPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 flex-row", sidebar: "w-64 p-4 border-r border-border", pane: "flex-1 p-4" };
mount(() => {
  const opened = signal(false);
  const bounds = signal({ x: 256, y: 0, width: 768, height: 768 });
  return (
    <Window id="main" title="Cover pane">
      <View class={classes.root}>
        <View class={classes.sidebar}>
          <Text>Conversations</Text>
        </View>
        <View
          testID="pane"
          class={classes.pane}
          onLayout={(e) =>
            bounds.set({
              x: e.bounds.origin.x,
              y: e.bounds.origin.y,
              width: e.bounds.size.width,
              height: e.bounds.size.height,
            })
          }
        >
          <Button onPress={() => opened.set(true)}>Add people</Button>
        </View>
        <CoverPage testID="cover" open={opened()} onOpenChange={opened.set} title="Add people" container={bounds()}>
          <Text>Teammate 1</Text>
        </CoverPage>
      </View>
    </Window>
  );
});
