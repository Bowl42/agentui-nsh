// Gallery shows the native folder picker and its supported interaction states.
import { View, signal } from "nsh";
import { FolderPicker } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
const files = [
  {
    id: "acme/src",
    name: "src",
    directory: true,
    children: [
      { id: "app", name: "app.ts", size: 120 },
      { id: "test", name: "app.test.ts", size: 80 },
    ],
  },
  { id: "acme/docs", name: "docs", directory: true, children: [] },
  { id: "locked", name: "locked", directory: true, disabled: true },
  { id: "readme", name: "README.md", size: 240 },
];
export const page: Page = {
  id: "folder-picker",
  title: "Folder picker",
  group: "components",
  render: () => {
    const opened = signal(false);
    const loading = signal(false);
    const embedded = signal(false);
    const message = signal("No folder chosen");
    const navigation = signal("");
    return (
      <View class={frame}>
        <Button onPress={() => opened.set(true)}>Choose folder</Button>
        <Button onPress={() => loading.set(true)}>Loading folder</Button>
        <FolderPicker
          open={loading()}
          onOpenChange={loading.set}
          folder={{ id: "~", name: "Home", directory: true }}
          onChoose={() => {}}
        />
        <Button variant="outline" onPress={() => embedded.set(!embedded())}>
          Toggle embedded panel
        </Button>
        <Text>{message()}</Text>
        <Text>{navigation()}</Text>
        <FolderPicker
          open={opened() || embedded()}
          embedded={embedded()}
          onOpenChange={(value) => opened.set(value)}
          folder={{ id: "acme", name: "acme", directory: true, children: files }}
          files="dimmed"
          onNavigate={(path) => navigation.set(`Navigated ${path}`)}
          onChoose={(file) => message.set(`Chosen ${file.name}`)}
        />
      </View>
    );
  },
};
