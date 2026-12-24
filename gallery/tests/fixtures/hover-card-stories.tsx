// HoverCard side placement and nested preview stories with fictional people.
// agentui's composition: the Trigger renders the Button, the Content says its side.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Dialog, DialogHeader, DialogTitle, HoverCard, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 items-center justify-center gap-4", row: "flex-row gap-4" };
mount(() => {
  const opened = signal(false);
  return (
    <Window id="main" title="Hover cards" defaultSize={{ width: 1000, height: 800 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          {(["top", "bottom", "left", "right"] as const).map((side) => (
            <HoverCard
              delay={100}
              closeDelay={100}
              side={side}
              trigger={<Button testID={`trigger:${side}`}>{side}</Button>}
            >
              <Text>{`Preview ${side}`}</Text>
            </HoverCard>
          ))}
        </View>
        <Button testID="dialog-trigger" onPress={() => opened.set(true)}>
          Share chat
        </Button>
        <Text testID="outside">Preview members</Text>
        {/* agentui's composition: the title in DialogHeader (the TSX library's title prop). */}
        <Dialog open={opened()} onOpenChange={(e) => opened.set(e.open)}>
          <DialogHeader>
            <DialogTitle>Share chat</DialogTitle>
          </DialogHeader>
          <HoverCard delay={100} closeDelay={100} trigger={<Button testID="member">sam</Button>}>
            <Text>Owner of this workspace.</Text>
          </HoverCard>
        </Dialog>
      </View>
    </Window>
  );
});
