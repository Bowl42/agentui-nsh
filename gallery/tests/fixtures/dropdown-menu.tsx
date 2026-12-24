// Source menu keyboard and check/radio/submenu stories with fictional actions.
// agentui's composition: the Trigger renders the Button; checkable rows are CheckboxItem and a
// RadioGroup's RadioItems; the submenu is Sub, SubTrigger and SubContent.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Button,
  Icon,
  Text,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
} from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4" };
mount(() => {
  const checked = signal(true);
  const radio = signal("basic");
  const selected = signal("");
  return (
    <Window id="main" title="Menu stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <DropdownMenu
          title="Document actions"
          trigger={
            <Button testID="trigger" focusStyle={{ opacity: 0.75 }}>
              Actions
            </Button>
          }
        >
          <DropdownMenuItem onPress={() => selected.set("copy")}>
            <Icon name="Copy01" />
            Copy
            <DropdownMenuShortcut>Command C</DropdownMenuShortcut>
          </DropdownMenuItem>
          <DropdownMenuItem disabled>Unavailable</DropdownMenuItem>
          <DropdownMenuCheckboxItem
            testID="check"
            checked={checked()}
            closeOnClick={false}
            onCheckedChange={(e) => checked.set(e.checked)}
          >
            Show details
          </DropdownMenuCheckboxItem>
          <DropdownMenuRadioGroup value={radio()} onValueChange={(e) => radio.set(e.value)}>
            <DropdownMenuRadioItem value="basic" closeOnClick={false}>
              Basic
            </DropdownMenuRadioItem>
            <DropdownMenuRadioItem value="pro" closeOnClick={false}>
              Pro
            </DropdownMenuRadioItem>
          </DropdownMenuRadioGroup>
          <DropdownMenuSub>
            <DropdownMenuSubTrigger>More</DropdownMenuSubTrigger>
            <DropdownMenuSubContent>
              <DropdownMenuItem onPress={() => selected.set("duplicate")}>Duplicate</DropdownMenuItem>
            </DropdownMenuSubContent>
          </DropdownMenuSub>
          <DropdownMenuItem variant="destructive" onPress={() => selected.set("remove")}>
            Remove
          </DropdownMenuItem>
        </DropdownMenu>
        <Text>{`Selected: ${selected()}`}</Text>
      </View>
    </Window>
  );
});
