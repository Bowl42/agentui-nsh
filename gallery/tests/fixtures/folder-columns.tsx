// App-owned folder data exercises lazy loads, creation and places without filesystem access.
import { PhoneMetrics } from "./phone-metrics";
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FolderPicker, type ViewerFile } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-4" };
const initial: ViewerFile = {
  id: "~",
  name: "~",
  directory: true,
  children: [
    {
      id: "~/code",
      name: "code",
      directory: true,
      children: [
        { id: "~/code/app", name: "app", directory: true, children: [] },
        { id: "~/code/samples", name: "samples", directory: true },
      ],
    },
    { id: "~/docs", name: "Documents", directory: true, children: [] },
    { id: "~/downloads", name: "Downloads", directory: true, children: [] },
    { id: "~/pictures", name: "Pictures", directory: true, children: [] },
    { id: "~/readme", name: "readme.txt" },
  ],
};
mount(() => {
  const withPlaces = signal(true);
  const dimmed = signal(false),
    delayed = signal(false);
  const open = signal(false),
    root = signal(initial),
    place = signal("home"),
    chosen = signal(""),
    calls = signal(0),
    requested = signal(""),
    finished = signal(false);
  const update = (file: ViewerFile, id: string, child: ViewerFile): ViewerFile =>
    file.id === id
      ? { ...file, children: [...(file.children ?? []), child] }
      : { ...file, children: file.children?.map((f) => update(f, id, child)) };
  return (
    <Window id="main" title="Folder columns">
      <PhoneMetrics />
      <View class={classes.root}>
        <Button onPress={() => withPlaces.set(false)}>No places</Button>
        <Button onPress={() => delayed.set(true)}>Delayed loading</Button>
        <Button onPress={() => dimmed.set(true)}>Dim files</Button>
        <Button onPress={() => open.set(true)}>Choose folder</Button>
        <Button onPress={() => finished.set(true)}>Finish loading</Button>
        <FolderPicker
          open={open()}
          onOpenChange={open.set}
          folder={place() === "home" ? root() : { id: "recent", name: "Recent", directory: true, children: [] }}
          places={
            withPlaces()
              ? [
                  { id: "home", name: "Home" },
                  { id: "recent", name: "Recent" },
                ]
              : undefined
          }
          selected={chosen() || undefined}
          place={place()}
          onPlaceChange={place.set}
          files={dimmed() ? "dimmed" : "hidden"}
          onChoose={(f) => {
            chosen.set(f.id);
            calls.set(calls() + 1);
          }}
          onLoad={async (f, { signal }) => {
            requested.set(f.id);
            await new Promise<void>((resolve) => {
              if (delayed()) {
                setTimeout(resolve, 1500);
                return;
              }
              const poll = () => {
                if (signal.aborted || finished()) resolve();
                else setTimeout(poll, 20);
              };
              poll();
            });
            if (!signal.aborted)
              root.set(
                update(root(), f.id, { id: f.id + "/examples", name: "examples", directory: true, children: [] }),
              );
          }}
          onCreateFolder={async (parent, name) => {
            if (name === "exists") throw new Error("A folder with that name already exists");
            root.set(update(root(), parent.id, { id: parent.id + "/" + name, name, directory: true, children: [] }));
          }}
        />
        <Text testID="chosen">{chosen()}</Text>
        <Text testID="calls">{String(calls())}</Text>
        <Text testID="requested">{requested()}</Text>
      </View>
    </Window>
  );
});
