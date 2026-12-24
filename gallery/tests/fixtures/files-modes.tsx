// File modes exercise caller previews, disabled tiles and persistent selection across presentations.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1" };
const files: ViewerFile[] = [
  { id: "hero", name: "hero.png", caption: "Cover", size: 100 },
  { id: "disabled", name: "disabled.png", disabled: true },
  { id: "second", name: "second.png", size: 200 },
  { id: "spec", name: "spec.pdf", caption: "12 pages" },
  {
    id: "src",
    name: "src",
    directory: true,
    children: [{ id: "lib", name: "lib", directory: true, children: [{ id: "code", name: "code.ts" }] }],
  },
];
mount(() => {
  const selected = signal<string | null>("hero"),
    opened = signal("");
  return (
    <Window id="main" title="File modes">
      <View class={classes.root}>
        <Button onPress={() => selected.set("code")}>Nested file</Button>
        <FilesViewer
          name="assets"
          files={files}
          defaultView="grid"
          selected={selected()}
          onSelect={(file) => selected.set(file.id)}
          onOpen={(file) => opened.set(file.id)}
          preview={(file) => (file.id === "hero" ? <Text testID="caller-preview">Cover preview</Text> : undefined)}
        />
        <Text testID="selection">{selected()}</Text>
        <Text testID="opened">{opened()}</Text>
      </View>
    </Window>
  );
});
