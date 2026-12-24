// In-window menus: disabled, checked, radio, destructive and nested actions.
import { signal, View } from "nsh";
import { Menubar, MenubarMenu, MenubarItem, MenubarSub, MenubarSeparator, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
function Demo() {
  const result = signal("No action");
  const details = signal(false);
  const mode = signal("compact");
  return (
    <View class="gap-6">
      <Menubar label="Workspace actions">
        <MenubarMenu title="File" testID="menubar-file">
          <MenubarItem icon="Copy01" onSelect={() => result.set("Copied")}>
            Copy
          </MenubarItem>
          <MenubarItem disabled>Unavailable</MenubarItem>
          <MenubarSub label="More">
            <MenubarItem onSelect={() => result.set("Duplicated")}>Duplicate</MenubarItem>
          </MenubarSub>
          <MenubarSeparator />
          <MenubarItem variant="destructive" onSelect={() => result.set("Removed")}>
            Remove
          </MenubarItem>
        </MenubarMenu>
        <MenubarMenu title="View" testID="menubar-view">
          <MenubarItem checked={details()} closeOnSelect={false} onSelect={() => details.set(!details())}>
            Show details
          </MenubarItem>
          <MenubarSeparator />
          <MenubarItem role="menuitemradio" checked={mode() === "compact"} onSelect={() => mode.set("compact")}>
            Compact
          </MenubarItem>
          <MenubarItem role="menuitemradio" checked={mode() === "comfortable"} onSelect={() => mode.set("comfortable")}>
            Comfortable
          </MenubarItem>
        </MenubarMenu>
        <MenubarMenu title="Unavailable" disabled>
          <MenubarItem>Not available</MenubarItem>
        </MenubarMenu>
      </Menubar>
      <Text>{result()}</Text>
    </View>
  );
}
export const page: Page = { id: "menubar", title: "Menubar", group: "ui", render: () => <Demo /> };
