// Gallery states for the context-menu pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, ContextMenu, ContextMenuItem, ContextMenuSeparator } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  const result = signal("Choose an action");
  return (
    <View class="gap-6">
      <ContextMenu
        trigger={
          <Button testID="context-trigger" variant="outline">
            Secondary click for actions
          </Button>
        }
      >
        <ContextMenuItem onPress={() => result.set("Copied")}>Copy</ContextMenuItem>
        <ContextMenuItem disabled>Unavailable</ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem variant="destructive">Remove</ContextMenuItem>
      </ContextMenu>
      <Text>{result()}</Text>
    </View>
  );
}
export const page: Page = { id: "context-menu", title: "Context menu", group: "ui", render: () => <Demo /> };
