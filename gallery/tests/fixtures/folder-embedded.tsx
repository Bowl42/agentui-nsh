// Embedded picker preserves caller validation without imposing a modal dialog.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FolderPicker } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-3" };
mount(() => {
  const selected = signal(""),
    auto = signal(false);
  return (
    <Window id="main" title="Embedded folder picker">
      <View class={classes.root}>
        <Button onPress={() => auto.set(true)}>Autofocus panel</Button>
        <If
          when={auto()}
          else={
            <FolderPicker
              open
              embedded
              onOpenChange={() => {}}
              folder={{
                id: "acme",
                name: "acme",
                directory: true,
                children: [
                  { id: "docs", name: "Documents", directory: true, children: [] },
                  { id: "pictures", name: "Pictures", directory: true, children: [] },
                  { id: "readme", name: "readme.txt" },
                ],
              }}
              files="dimmed"
              onChoose={() => {}}
              onSelect={(file) => selected.set(file.id)}
              canChoose={(file) => file.id !== "docs"}
              status={selected() === "docs" ? "Not a git repository" : undefined}
            />
          }
        >
          {() => (
            <FolderPicker
              open
              embedded
              autoFocus
              onOpenChange={() => {}}
              folder={{ id: "acme", name: "acme", directory: true, children: [] }}
              onChoose={() => {}}
              onNavigate={(path) => selected.set(path)}
            />
          )}
        </If>
        <Text>{`Selection ${selected()}`}</Text>
      </View>
    </Window>
  );
});
