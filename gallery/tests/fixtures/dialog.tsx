// Dialog geometry and close-veto fixture, using fictional editable content.
import { PhoneMetrics } from "./phone-metrics";
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Dialog, DialogFooter, DialogHeader, DialogTitle, Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background" };
mount(() => {
  const open = signal(true);
  const size = signal<"default" | "wide" | "full">("default");
  const requests = signal(0);
  const tall = signal(false);
  const showClose = signal(true);
  return (
    <Window id="main" title="Dialog fixture" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        {/* agentui's composition: the title in DialogHeader, the actions in DialogFooter (the TSX
            library's title and footer props); the dialog's own content scrolls, the footer kept at
            its foot. */}
        <Dialog
          showCloseButton={showClose()}
          testID="dialog"
          open={open()}
          size={size()}
          onOpenChange={() => requests.set(requests() + 1)}
        >
          <DialogHeader>
            <DialogTitle>Edit item</DialogTitle>
          </DialogHeader>
          <PhoneMetrics />
          <Text>{`Requests: ${requests()}`}</Text>
          <Button testID="hide-close" onPress={() => showClose.set(false)}>
            Hide close
          </Button>
          <Button testID="tall" onPress={() => tall.set(true)}>
            Tall content
          </Button>
          <If when={tall()}>
            {Array.from({ length: 100 }, (_, i) => (
              <Text>{`Detail ${i + 1}`}</Text>
            ))}
          </If>
          <Button testID="wide" onPress={() => size.set("wide")}>
            Wide
          </Button>
          <Button testID="full" onPress={() => size.set("full")}>
            Full
          </Button>
          <DialogFooter testID="footer">
            <Button testID="cancel" variant="outline" onPress={() => open.set(false)}>
              Cancel
            </Button>
            <Button testID="save" onPress={() => open.set(false)}>
              Save
            </Button>
          </DialogFooter>
        </Dialog>
      </View>
    </Window>
  );
});
