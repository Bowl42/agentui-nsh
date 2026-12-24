// Own-header overlay states retain boundary navigation and pending item presentation.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ViewerOverlay } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1" };
mount(() => {
  const open = signal(false),
    pending = signal(false),
    selected = signal("home");
  return (
    <Window id="main" title="Overlay controls">
      <View class={classes.root}>
        <Button onPress={() => open.set(true)}>View image</Button>
        <Button
          onPress={() => {
            pending.set(true);
            open.set(true);
          }}
        >
          Pending images
        </Button>
        <ViewerOverlay
          open={open()}
          onOpenChange={open.set}
          selected={selected()}
          onSelect={selected.set}
          items={[
            { id: "icon", name: "App icon" },
            { id: "home", name: "Home page" },
            { id: "mark", name: "Small mark", loading: pending() },
            { id: "inbox", name: "Inbox" },
          ]}
          labels={{ items: "Images", previous: "Previous image", next: "Next image" }}
        >
          <Text>Preview</Text>
        </ViewerOverlay>
      </View>
    </Window>
  );
});
