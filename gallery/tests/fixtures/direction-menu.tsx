// Isolates the native RTL submenu key routing from the gallery navigation.
// agentui's composition: the Trigger renders the Button; the submenu is Sub, SubTrigger and SubContent.
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  DirectionProvider,
  ContextMenu,
  ContextMenuItem,
  ContextMenuSub,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
  Button,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  Menubar,
  MenubarMenu,
  MenubarSub,
  MenubarCheckboxItem,
  MenubarRadioGroup,
  MenubarRadioItem,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
} from "agentui-nsh/ui";
const classes = { root: "p-8 items-center" };
mount(() => {
  const selected = signal("");
  return (
    <Window id="main" title="RTL menu" defaultSize={{ width: 700, height: 500 }}>
      <DirectionProvider direction="rtl">
        <View class={classes.root}>
          <DropdownMenu trigger={<Button focusStyle={{ opacity: 0.75 }}>Chat actions</Button>}>
            <DropdownMenuItem focusStyle={{ opacity: 0.75 }}>Rename</DropdownMenuItem>
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>Move to</DropdownMenuSubTrigger>
              <DropdownMenuSubContent>
                <DropdownMenuItem focusStyle={{ opacity: 0.75 }} onPress={() => selected.set("Moved to Research")}>
                  Research
                </DropdownMenuItem>
                <DropdownMenuItem onPress={() => selected.set("Moved to Ops")}>Ops</DropdownMenuItem>
              </DropdownMenuSubContent>
            </DropdownMenuSub>
            <DropdownMenuItem focusStyle={{ opacity: 0.75 }}>Delete</DropdownMenuItem>
          </DropdownMenu>
          <ContextMenu trigger={<Button testID="context">Context</Button>}>
            <ContextMenuSub>
              <ContextMenuSubTrigger>Send to</ContextMenuSubTrigger>
              <ContextMenuSubContent>
                <ContextMenuItem focusStyle={{ opacity: 0.75 }} onPress={() => selected.set("Sent")}>
                  Inbox
                </ContextMenuItem>
              </ContextMenuSubContent>
            </ContextMenuSub>
          </ContextMenu>
          <Menubar>
            <MenubarMenu testID="view-menu" title="View">
              <MenubarSub label="Panels">
                <MenubarCheckboxItem focusStyle={{ opacity: 0.75 }}>Sidebar</MenubarCheckboxItem>
              </MenubarSub>
              <MenubarSub label="Layout">
                <MenubarRadioGroup disabled defaultValue="grid">
                  <MenubarRadioItem value="grid">Grid</MenubarRadioItem>
                </MenubarRadioGroup>
                <MenubarRadioGroup defaultValue="list">
                  <MenubarRadioItem value="list" focusStyle={{ opacity: 0.75 }}>List</MenubarRadioItem>
                </MenubarRadioGroup>
              </MenubarSub>
            </MenubarMenu>
          </Menubar>
          <DropdownMenu trigger={<Button>Sort</Button>}>
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>Sort by</DropdownMenuSubTrigger>
              <DropdownMenuSubContent>
                <DropdownMenuRadioGroup disabled defaultValue="size">
                  <DropdownMenuRadioItem value="size">Size</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
                <DropdownMenuItem focusStyle={{ opacity: 0.75 }}>Name</DropdownMenuItem>
              </DropdownMenuSubContent>
            </DropdownMenuSub>
          </DropdownMenu>
          <Text>{selected()}</Text>
        </View>
      </DirectionProvider>
    </Window>
  );
});
