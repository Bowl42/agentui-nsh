// Source width, descriptions, destructive keyboard state and side placements.
// agentui's composition: the Trigger renders the Button; icons and shortcuts are item children.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  Button,
  Icon,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-16 gap-6 items-start", wide: "w-72", sides: "flex-row gap-4", description: "w-72" };
mount(() => {
  const result = signal("");
  return (
    <Window id="main" title="Dropdown variants" defaultSize={{ width: 900, height: 700 }}>
      <View class={classes.root}>
        <DropdownMenu trigger={<Button testID="more">More</Button>}>
          <DropdownMenuItem>
            <Icon name="Share03" />
            Open in the system browser
          </DropdownMenuItem>
          <DropdownMenuItem>
            <Icon name="Copy01" />
            Copy link
          </DropdownMenuItem>
        </DropdownMenu>
        <DropdownMenu
          trigger={
            <Button testID="wide" class={classes.wide}>
              Workspace
            </Button>
          }
        >
          <DropdownMenuItem>Rename</DropdownMenuItem>
          <DropdownMenuItem>Leave</DropdownMenuItem>
        </DropdownMenu>
        <DropdownMenu class={classes.description} trigger={<Button testID="descriptions">Search another way</Button>}>
          <DropdownMenuItem
            description="Every conversation's messages, not just their titles"
            onPress={() => result.set("messages")}
          >
            Search messages
          </DropdownMenuItem>
          <DropdownMenuItem description="By file name, in this project">
            <Icon name="Copy01" />
            Search files
          </DropdownMenuItem>
          <DropdownMenuItem>Search the web</DropdownMenuItem>
        </DropdownMenu>
        <DropdownMenu title="Release notes.md" trigger={<Button testID="actions">Actions</Button>}>
          <DropdownMenuItem>
            Rename
            <DropdownMenuShortcut>⌘R</DropdownMenuShortcut>
          </DropdownMenuItem>
          <DropdownMenuItem>Share</DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem>Archive</DropdownMenuItem>
          <DropdownMenuItem variant="destructive" onPress={() => result.set("deleted")}>
            Delete
          </DropdownMenuItem>
        </DropdownMenu>
        <View class={classes.sides}>
          {(["top", "bottom", "left", "right"] as const).map((side) => (
            <DropdownMenu side={side} trigger={<Button testID={`side-${side}`}>{side}</Button>}>
              <DropdownMenuItem>Profile</DropdownMenuItem>
              <DropdownMenuItem>Billing</DropdownMenuItem>
              <DropdownMenuItem>Settings</DropdownMenuItem>
            </DropdownMenu>
          ))}
        </View>
        <Text>Result: {result()}</Text>
      </View>
    </Window>
  );
});
