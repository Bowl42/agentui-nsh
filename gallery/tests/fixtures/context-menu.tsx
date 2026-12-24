// Source context-menu secondary-click and check/radio/submenu stories with fictional actions.
// agentui's composition: icons and shortcuts are item children, checkbox and radio items their own parts.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Button,
  Icon,
  Text,
  ContextMenu,
  ContextMenuCheckboxItem,
  ContextMenuItem,
  ContextMenuRadioGroup,
  ContextMenuRadioItem,
  ContextMenuShortcut,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
} from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4" };
mount(() => {
  const checked = signal(true);
  const radio = signal("basic");
  const selected = signal("");
  return (
    <Window id="main" title="Context menu stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <ContextMenu
          title="report.pdf"
          trigger={
            <Button testID="trigger" focusStyle={{ opacity: 0.75 }}>
              Actions
            </Button>
          }
        >
          <ContextMenuItem onPress={() => selected.set("copy")}>
            <Icon name="Copy01" />
            Copy
            <ContextMenuShortcut>Command C</ContextMenuShortcut>
          </ContextMenuItem>
          <ContextMenuItem disabled>Unavailable</ContextMenuItem>
          <ContextMenuCheckboxItem
            testID="check"
            checked={checked()}
            closeOnClick={false}
            onCheckedChange={(e) => checked.set(e.checked)}
          >
            Show details
          </ContextMenuCheckboxItem>
          <ContextMenuRadioGroup value={radio()} onValueChange={(e) => radio.set(e.value)}>
            <ContextMenuRadioItem value="basic" closeOnClick={false}>
              Basic
            </ContextMenuRadioItem>
            <ContextMenuRadioItem value="pro" closeOnClick={false}>
              Pro
            </ContextMenuRadioItem>
          </ContextMenuRadioGroup>
          <ContextMenuSub>
            <ContextMenuSubTrigger>
              <Icon name="Copy01" />
              <Text testID="rich-more">More</Text>
            </ContextMenuSubTrigger>
            <ContextMenuSubContent>
              <ContextMenuItem onPress={() => selected.set("duplicate")}>Duplicate</ContextMenuItem>
            </ContextMenuSubContent>
          </ContextMenuSub>
          <ContextMenuItem variant="destructive" onPress={() => selected.set("remove")}>
            Remove
          </ContextMenuItem>
        </ContextMenu>
        <Text>{`Selected: ${selected()}`}</Text>
      </View>
    </Window>
  );
});
