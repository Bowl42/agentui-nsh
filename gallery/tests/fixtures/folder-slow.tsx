// Deferred folder loader records cancellation and exposes completion without network or filesystem access.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FolderPicker, type ViewerFile } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4" };
mount(() => {
  const open = signal(true),
    version = signal(0),
    files = signal<readonly ViewerFile[]>(["alpha", "beta", "gamma"].map((id) => ({ id, name: id, directory: true })));
  const calls: { id: string; signal: AbortSignal; resolve: () => void }[] = [];
  const show = () => {
    version();
    return calls.map((c) => `${c.id}:${c.signal.aborted ? "aborted" : "active"}`).join(",");
  };
  return (
    <Window id="main" title="Deferred folders">
      <View class={classes.root}>
        <Button onPress={() => calls.at(-1)?.resolve()}>Resolve latest</Button>
        <If when={open()}>
          <FolderPicker
            embedded
            open
            defaultView="list"
            onOpenChange={(value) => {
              open.set(value);
              queueMicrotask(() => version.set(version() + 1));
            }}
            folder={{ id: "root", name: "Folders", directory: true, children: files() }}
            onChoose={() => {}}
            onLoad={(file, { signal }) =>
              new Promise<void>((resolve) => {
                signal.addEventListener("abort", () => version.set(version() + 1));
                calls.push({
                  id: file.id,
                  signal,
                  resolve: () => {
                    files.set(
                      files().map((f) =>
                        f.id === file.id
                          ? {
                              ...f,
                              children: [{ id: file.id + "/child", name: "child", directory: true, children: [] }],
                            }
                          : f,
                      ),
                    );
                    resolve();
                  },
                });
                version.set(version() + 1);
              })
            }
          />
        </If>
        <Text testID="requests">{show()}</Text>
      </View>
    </Window>
  );
});
