// The caller owns debounced remote results; FilesViewer owns only field, selection and open interactions.
import { mount, View, signal, effect, batch } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const root = "flex-1";
const lib: ViewerFile = {
  id: "src/lib",
  name: "lib",
  directory: true,
  children: [
    { id: "src/lib/debounce.ts", name: "debounce.ts" },
    { id: "src/lib/utils.ts", name: "utils.ts" },
  ],
};
const files: ViewerFile[] = [
  { id: "src", name: "src", directory: true, children: [lib] },
  { id: "public", name: "public", directory: true, children: [] },
];
const flatten = (items: readonly ViewerFile[], parent = "acme"): ViewerFile[] =>
  items.flatMap((file) => [
    { ...file, description: parent, children: undefined },
    ...flatten(file.children ?? [], file.id),
  ]);
mount(() => {
  const query = signal(""),
    folder = signal<ViewerFile | undefined>(undefined),
    results = signal<ViewerFile[]>([]),
    searching = signal(false),
    selected = signal<string | null>(null),
    opened = signal("");
  const level = () => folder()?.children ?? files;
  effect(() => {
    const term = query().toLowerCase(),
      source = level();
    if (!term) return;
    const timer = setTimeout(() => {
      batch(() => {
        results.set(flatten(source).filter((file) => file.name.toLowerCase().includes(term)));
        searching.set(false);
      });
    }, 300);
    return () => clearTimeout(timer);
  });
  return (
    <Window id="main" title="File search">
      <View class={root}>
        <FilesViewer
          name={folder()?.name ?? "acme"}
          files={query() ? results() : level()}
          query={query()}
          onQueryChange={(value) =>
            batch(() => {
              query.set(value);
              searching.set(!!value);
              if (!value) results.set([]);
            })
          }
          filtering="manual"
          searching={searching()}
          selected={selected()}
          onSelect={(file) => selected.set(file.id)}
          folderAction={query() ? "open" : "expand"}
          onBack={folder() ? () => folder.set(undefined) : undefined}
          onOpen={(file) => {
            opened.set(file.id);
            if (file.directory)
              batch(() => {
                query.set("");
                results.set([]);
                folder.set(file.id === lib.id ? lib : files.find((f) => f.id === file.id));
                selected.set(null);
              });
          }}
        />
        <Text testID="opened-file">{opened()}</Text>
      </View>
    </Window>
  );
});
