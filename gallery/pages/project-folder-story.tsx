// A caller-owned FolderPicker footer appends the chosen directory to native project options.
import { signal } from "nsh";
import { FolderPicker, type ViewerFile, ProjectPicker } from "agentui-nsh";
import type { AppProject } from "agentui/native";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const tree: ViewerFile = {
  id: "~",
  name: "Home",
  directory: true,
  children: [
    {
      id: "~/code",
      name: "code",
      directory: true,
      children: [{ id: "~/code/example", name: "example", directory: true, children: [] }],
    },
  ],
};
export function ProjectFolderStory() {
  const items = signal<AppProject[]>([{ id: "app", path: "~/code/app" }]),
    value = signal<string | null>("app"),
    opened = signal(false),
    browsed = signal(0);
  return (
    <>
      <ProjectPicker
        testID="folder-project"
        variant="outline"
        projects={items()}
        value={value()}
        onValueChange={value.set}
        footer={
          <Button
            variant="ghost"
            onPress={() => {
              browsed.set(browsed() + 1);
              opened.set(true);
            }}
          >
            Browse folders…
          </Button>
        }
      />
      <Text>{`Browsed: ${browsed()}`}</Text>
      <FolderPicker
        open={opened()}
        onOpenChange={opened.set}
        folder={tree}
        onChoose={(folder) => {
          items.set([...items(), { id: folder.id, path: folder.id }]);
          value.set(folder.id);
          opened.set(false);
        }}
      />
    </>
  );
}
export const page: Page = {
  id: "project-folder-story",
  title: "Project Folder Footer",
  group: "components",
  render: ProjectFolderStory,
};
