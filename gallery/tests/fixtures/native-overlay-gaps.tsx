// Minimal nsh/base reproductions: submenu child key routing and Sheet Escape from Input.
import { mount, signal, View, Text, type InputRef } from "nsh";
import { Window } from "nsh/desktop";
import { Input, Menu, MenuItem, Submenu, Button, Sheet } from "nsh/base";
const classes = { root: "p-4 gap-4", popup: "bg-popover p-4", input: "w-64 h-8" };
mount(() => {
  const opened = signal(false);
  const selected = signal(false);
  let input: InputRef | undefined;
  return (
    <Window id="main" title="Native overlay gaps" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <Menu
          trigger={
            <Button testID="menu">
              <Text>Menu</Text>
            </Button>
          }
          popupClass={classes.popup}
        >
          <Submenu
            trigger={
              <MenuItem closeOnSelect={false}>
                <Text>More</Text>
              </MenuItem>
            }
          >
            <MenuItem testID="child" focusStyle={{ opacity: 0.75 }} onSelect={() => selected.set(true)}>
              <Text>Child</Text>
            </MenuItem>
          </Submenu>
        </Menu>
        <Button testID="sheet" onPress={() => opened.set(true)}>
          <Text>Sheet</Text>
        </Button>
        <Sheet
          open={opened()}
          onOpenChange={(e) => opened.set(e.open)}
          onOpen={() => input?.focus()}
          popupClass={classes.popup}
        >
          <Input testID="input" class={classes.input} ref={(r) => (input = r)} focusStyle={{ opacity: 0.75 }} />
        </Sheet>
        <Text>{selected() ? "Child selected" : "Nothing selected"}</Text>
      </View>
    </Window>
  );
});
