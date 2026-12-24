// Source joined toggles, outline icons and separated ranges use native selection and focus.
// agentui's idiom: the group holds the pressed values and joins its items with `spacing={0}`
// (agentui's default spacing is 2), `orientation` lays it out; icons are children.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Icon, ToggleGroup, ToggleGroupItem } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6 items-start" };
mount(() => {
  const selected = signal("All runs");
  return (
    <Window id="main" title="Joined toggles" defaultSize={{ width: 600, height: 600 }}>
      <View class={classes.root}>
        <ToggleGroup
          variant="outline"
          spacing={0}
          accessibilityLabel="Filter"
          value={[selected()]}
          onValueChange={(e) => e.value.length && selected.set(e.value[0])}
        >
          {["All runs", "Failed"].map((label) => (
            <ToggleGroupItem value={label}>{label}</ToggleGroupItem>
          ))}
        </ToggleGroup>
        <ToggleGroup testID="icons" variant="outline" size="sm" spacing={0} multiple accessibilityLabel="Style">
          <ToggleGroupItem testID="bold" accessibilityLabel="Bold" value="bold">
            <Icon name="TextBold" />
          </ToggleGroupItem>
          <ToggleGroupItem testID="italic" accessibilityLabel="Italic" value="italic">
            <Icon name="TextItalic" />
          </ToggleGroupItem>
          <ToggleGroupItem testID="underline" accessibilityLabel="Underline" value="underline">
            <Icon name="TextUnderline" />
          </ToggleGroupItem>
        </ToggleGroup>
        <ToggleGroup
          testID="spaced"
          variant="outline"
          size="sm"
          spacing={2}
          accessibilityLabel="Date range"
          defaultValue={["today"]}
        >
          <ToggleGroupItem testID="today" value="today">
            Today
          </ToggleGroupItem>
          <ToggleGroupItem testID="week" value="week">
            This week
          </ToggleGroupItem>
          <ToggleGroupItem value="month">This month</ToggleGroupItem>
        </ToggleGroup>
        <ToggleGroup
          testID="vertical"
          variant="outline"
          orientation="vertical"
          size="sm"
          spacing={0}
          accessibilityLabel="Run status"
          defaultValue={["all"]}
        >
          <ToggleGroupItem testID="all" value="all">
            All
          </ToggleGroupItem>
          <ToggleGroupItem testID="running" value="running">
            Running
          </ToggleGroupItem>
          <ToggleGroupItem value="completed">Completed</ToggleGroupItem>
          <ToggleGroupItem value="failed">Failed</ToggleGroupItem>
        </ToggleGroup>
      </View>
    </Window>
  );
});
