// Gallery shows the native files viewer and its supported interaction states.
import { View, signal } from "nsh";
import { FilesViewer } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
const files = [
  {
    id: "src",
    name: "src",
    directory: true,
    children: [
      { id: "app", name: "app.ts", size: 120 },
      { id: "test", name: "app.test.ts", size: 80 },
    ],
  },
  { id: "docs", name: "docs", directory: true, children: [] },
  { id: "locked", name: "locked", directory: true, disabled: true },
  { id: "readme", name: "README.md", size: 240, description: "Project notes" },
];
export const page: Page = {
  id: "files-viewer",
  title: "Files viewer",
  group: "components",
  render: () => {
    const message = signal("No selection");
    return (
      <View class={frame}>
        <FilesViewer
          name="acme"
          files={files}
          defaultExpanded={["src"]}
          onSelect={(file) => message.set(`Selected ${file.name}`)}
          onOpen={(file) => message.set(`Opened ${file.name}`)}
        />
        <Text>{message()}</Text>
      </View>
    );
  },
};
