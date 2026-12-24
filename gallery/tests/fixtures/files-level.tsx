// Native Tree fixture keeps level filtering independent from the global search field.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Button, Input } from "agentui-nsh/ui";
const folders: ViewerFile[] = [
  {
    id: "parent",
    name: "parent",
    directory: true,
    children: [
      { id: "alpha", name: "alpha", directory: true, children: [] },
      { id: "beta", name: "beta", directory: true, children: [] },
      { id: "disabled", name: "alphablocked", disabled: true },
    ],
  },
  { id: "other", name: "other", directory: true, children: [] },
];
mount(() => {
  const mode = signal("level"),
    prefix = signal("Ａ"),
    selected = signal<string | null>("parent");
  return (
    <Window id="main" title="File levels">
      <View class="flex-1">
        <View class="flex-row">
          <Button onPress={() => mode.set("count")}>Count</Button>
          <Button onPress={() => mode.set("columns")}>Metadata</Button>
        </View>
        <Input testID="prefix" accessibilityLabel="Prefix" value={prefix()} onChange={(e) => prefix.set(e.value)} />
        <FilesViewer
          name="Folders"
          count="level"
          files={
            mode() === "columns"
              ? [
                  { id: "old", name: "old", directory: true, children: [] },
                  { id: "setup.zip", name: "setup.zip", size: 48000000 },
                  { id: "notes.txt", name: "notes.txt", size: 812 },
                ]
              : mode() === "count"
                ? [
                    {
                      id: "parent",
                      name: "parent",
                      directory: true,
                      children: [{ id: "child", name: "child", status: "M" }],
                    },
                    folders[1],
                  ]
                : folders
          }
          levelFilter={mode() === "level" ? { folder: "parent", prefix: prefix() } : undefined}
          selected={selected()}
          onSelect={(file) => selected.set(file.id)}
          defaultExpanded={["parent"]}
        />
      </View>
    </Window>
  );
});
