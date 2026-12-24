// Command Default and Dialog stories: native search, stable ids and cancellation.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Command, Dialog, DialogHeader, DialogTitle, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", command: "w-80" };
const items = [
  { id: "calendar", label: "Calendar", group: "Suggestions" },
  { id: "emoji", label: "Search emoji", group: "Suggestions" },
  { id: "calculator", label: "Calculator", disabled: true, group: "Suggestions" },
  { id: "profile", label: "Profile", group: "Settings", shortcut: "mod+p" },
  { id: "agents", label: "Agents", group: "Settings", shortcut: "mod+a" },
  { id: "settings", label: "Settings", group: "Settings", shortcut: "mod+s" },
];
mount(() => {
  const opened = signal(false),
    selected = signal("Nothing selected");
  return (
    <Window id="main" title="Command stories" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        <Command
          class={classes.command}
          items={items}
          searchAccessibilityLabel="Search commands"
          onSelect={(e) => selected.set(e.id)}
        />
        <Text>{`Selected: ${selected()}`}</Text>
        <Button testID="open" focusStyle={{ opacity: 0.75 }} onPress={() => opened.set(true)}>
          Open command palette
        </Button>
        {/* agentui's composition: the title in DialogHeader (the TSX library's title prop). */}
        <Dialog open={opened()} onOpenChange={(e) => opened.set(e.open)}>
          <DialogHeader>
            <DialogTitle>Command Palette</DialogTitle>
          </DialogHeader>
          <Command
            autoFocus
            items={items}
            searchAccessibilityLabel="Palette search"
            onCancel={() => opened.set(false)}
            onSelect={(e) => selected.set(e.id)}
          />
        </Dialog>
      </View>
    </Window>
  );
});
