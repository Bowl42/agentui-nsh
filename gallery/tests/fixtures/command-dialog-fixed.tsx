// Fixed palettes keep their result viewport when filtering to a single command.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { CommandDialog, Command, Icon, Text } from "agentui-nsh/ui";
const classes = { row: "flex-row gap-2 items-center", heading: "px-2 py-2" };
mount(() => (
  <Window id="main" title="Command dialog" defaultSize={{ width: 1024, height: 768 }}>
    <CommandDialog size="fixed" testID="palette">
      <Command
        autoFocus
        testID="commands"
        searchAccessibilityLabel="Search commands"
        items={[
          { id: "calendar", label: "Calendar", group: "Suggestions" },
          { id: "calculator", label: "Calculator", group: "Suggestions" },
          { id: "settings", label: "Settings", group: "Preferences" },
        ]}
        renderGroup={(group) => (
          <Text testID={`heading-${group.heading}`} class={classes.heading}>
            {group.heading}
          </Text>
        )}
        renderItem={(item) => (
          <View class={classes.row}>
            <View testID={`icon-${item.id}`}>
              <Icon name="Search01" />
            </View>
            <Text testID={`text-${item.id}`}>{item.label}</Text>
          </View>
        )}
      />
    </CommandDialog>
  </Window>
));
