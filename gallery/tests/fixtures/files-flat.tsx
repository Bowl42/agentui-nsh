// Flat file navigation keeps loading and folder data caller-owned and restores keyboard intent on Back.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const root = "flex-1";
const folder: ViewerFile = { id: "folder", name: "folder", directory: true };
const child: ViewerFile = { id: "child", name: "child", directory: true, children: [] };
mount(() => {
  const current = signal(false),
    loaded = signal(false),
    selected = signal<string | null>(null),
    opened = signal("");
  return (
    <Window id="main" title="Flat files">
      <View class={root}>
        <Button onPress={() => loaded.set(true)}>Finish loading</Button>
        <FilesViewer
          name={current() ? "folder" : "Home"}
          files={current() ? (loaded() ? [child] : []) : [folder]}
          selected={selected()}
          onSelect={(f) => selected.set(f.id)}
          tree={false}
          openOn="click"
          folderAction="open"
          onOpen={(f) => {
            opened.set(f.id);
            current.set(true);
            selected.set(null);
          }}
          onUp={() => {
            current.set(false);
            selected.set("folder");
          }}
          loading={current() && !loaded()}
        />
        <Text testID="selected">{selected()}</Text>
        <Text testID="opened">{opened()}</Text>
      </View>
    </Window>
  );
});
