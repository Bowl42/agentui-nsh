// Cascading columns fixture covers loading, preview navigation, controlled widths and long virtualized levels.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const root = "flex-1";
const files: ViewerFile[] = [
  {
    id: "src",
    name: "src",
    directory: true,
    children: [
      { id: "components", name: "components", directory: true },
      { id: "lib", name: "lib", directory: true, children: [{ id: "code", name: "code.ts" }] },
    ],
  },
  { id: "public", name: "public", directory: true, children: [] },
  { id: "workspace", name: "acme-app", directory: true, description: "Git repository", children: [] },
];
const manyFiles: ViewerFile[] = Array.from({ length: 500 }, (_, i) => ({
  id: `folder-${i}`,
  name: `folder-${String(i).padStart(3, "0")}`,
  directory: true,
  children: [],
}));
mount(() => {
  const selected = signal<string | null>(null),
    opened = signal(""),
    expanded = signal(""),
    controlled = signal(false),
    requested = signal(""),
    many = signal(false);
  return (
    <Window id="main" title="Columns">
      <View class={root}>
        <Button onPress={() => controlled.set(!controlled())}>Controlled</Button>
        <Button
          onPress={() => {
            many.set(true);
            selected.set(null);
          }}
        >
          Many
        </Button>
        <FilesViewer
          name="acme"
          files={many() ? manyFiles : files}
          defaultView="columns"
          folderAction="open"
          selected={selected()}
          onSelect={(file) => selected.set(file.id)}
          onOpen={(file) => opened.set(file.id)}
          onExpandedChange={(_, file) => expanded.set(file?.id ?? "")}
          columnWidths={controlled() ? { 0: 240 } : undefined}
          onColumnWidthsChange={(widths) => requested.set(JSON.stringify(widths))}
        />
        <Text testID="selected">{selected()}</Text>
        <Text testID="opened">{opened()}</Text>
        <Text testID="expanded">{expanded()}</Text>
        <Text testID="requested">{requested()}</Text>
      </View>
    </Window>
  );
});
