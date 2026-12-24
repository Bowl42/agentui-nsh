// Native file-tree story states retain source ordering, metadata and disabled selection.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const sets: Record<string, ViewerFile[]> = {
  loading: [{ id: "src", name: "src", directory: true }],
  long: Array.from({ length: 100 }, (_, i) => ({ id: String(i), name: `file-${String(i).padStart(3, "0")}.txt` })),
  order: [
    { id: "notes", name: "notes.md", size: 900 },
    { id: "report", name: "report.pdf", size: 10, description: "From the app" },
    { id: "drafts", name: "drafts", directory: true, children: [] },
    { id: "plan", name: "plan.csv", size: 10 },
    { id: "archive", name: "archive", directory: true, children: [] },
  ],
  ties: [
    { id: "b", name: "b.txt", size: 10, modified: 1000 },
    { id: "big", name: "big.bin", size: 900, modified: 2000 },
    { id: "a", name: "a.txt", size: 10, modified: 1000 },
    { id: "c", name: "c.txt", size: 10, modified: 1000 },
  ],
  disabled: [
    { id: "a", name: "alpha", directory: true, children: [] },
    { id: "b", name: "beta", directory: true, disabled: true, children: [] },
    { id: "c", name: "charlie", directory: true, children: [] },
    { id: "d", name: "notes.txt", disabled: true },
  ],
  folders: [
    { id: "acme", name: "acme", directory: true, children: [] },
    { id: "app", name: "app", directory: true, children: [] },
  ],
  filter: [
    {
      id: "src",
      name: "src",
      directory: true,
      children: [{ id: "lib", name: "lib", directory: true, children: [{ id: "debounce", name: "debounce.ts" }] }],
    },
    { id: "readme", name: "README.md" },
    { id: "config", name: "config.json" },
    { id: "assets", name: "assets", directory: true, children: [] },
  ],
};
const classes = { root: "flex-1 p-4 gap-2", controls: "flex-row gap-2" };
mount(() => {
  const dataset = signal("order");
  const selection = signal("none");
  return (
    <Window id="main" title="Files stories">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Each of={Object.keys(sets)}>{(name) => <Button onPress={() => dataset.set(name())}>{name()}</Button>}</Each>
        </View>
        <Text>{`Selected ${selection()}`}</Text>
        {/* As agentui's stories: the app keeps the pick (`selected` is required there), and the
            app's order (its AppOrder story's `defaultSort: null`). */}
        <FilesViewer
          name="Files"
          files={sets[dataset()]!}
          defaultSort={null}
          selected={selection() === "none" ? null : selection()}
          onSelect={(file) => selection.set(file.id)}
        />
      </View>
    </Window>
  );
});
