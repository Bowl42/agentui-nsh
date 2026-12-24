// Viewer edit actions use a bounded draggable native dock and compact labels at narrow widths.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
// The frame and its edit buttons are the Rust ones (agentui's: the icon is the button's content).
import { ViewerFrame, ViewerEditButton } from "agentui-nsh";
import { Button, Icon, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", content: "flex-1 bg-muted" };
mount(() => {
  const narrow = signal(false);
  return (
    <Window id="main" title="Viewer edits">
      <View class={classes.root}>
        <Button onPress={() => narrow.set(!narrow())}>Narrow</Button>
        <View class={classes.root} style={{ width: narrow() ? 320 : 800 }}>
          <ViewerFrame
            name="notes.txt"
            edits={
              <>
                <ViewerEditButton label="Erase">
                  <Icon name="Cancel01" />
                </ViewerEditButton>
                <ViewerEditButton label="Resize">
                  <Icon name="Square" />
                </ViewerEditButton>
              </>
            }
          >
            <View class={classes.content}>
              <Text>Content</Text>
            </View>
          </ViewerFrame>
        </View>
      </View>
    </Window>
  );
});
