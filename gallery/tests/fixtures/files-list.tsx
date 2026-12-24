// FilesViewer's native Tree exposes the source story's nested selection and recursive facts.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, type ViewerFile } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const files: ViewerFile[] = [
  { id: "stories", name: ".storybook", directory: true, children: [] },
  {
    id: "src",
    name: "src",
    directory: true,
    children: [
      {
        id: "lib",
        name: "lib",
        directory: true,
        children: [
          { id: "debounce", name: "debounce.ts", status: "added" },
          { id: "utils", name: "utils.ts", status: "modified" },
        ],
      },
    ],
  },
  ...Array.from({ length: 8 }, (_, i) => ({
    id: `file${i}`,
    name: `file${i}.txt`,
    status: i === 0 ? "modified" : undefined,
  })),
];
const classes = { root: "flex-1 p-4" };
mount(() => {
  const selected = signal("debounce"),
    opened = signal("");
  return (
    <Window id="main" title="Files list">
      <View class={classes.root}>
        <Text testID="opened">{opened()}</Text>
        <FilesViewer
          name="acme"
          files={files}
          selected={selected()}
          defaultExpanded={["src", "lib"]}
          onSelect={(file) => selected.set(file.id)}
          onOpen={(file) => opened.set(file.id)}
        />
      </View>
    </Window>
  );
});
