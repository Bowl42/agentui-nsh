// Caller-owned context and Add actions use Composer shelves/tools and native controls.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button as BaseButton } from "nsh/base";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Select, Icon, Text, Button, DropdownMenu, DropdownMenuItem, DropdownMenuSeparator } from "agentui-nsh/ui";
const labels = { project: "Project: acme", environment: "Runs on Local", agent: "Agent: Coder", add: "Add" };
const classes = {
  root: "flex-1 p-4 justify-end",
  context: "flex-row items-center gap-2 px-4 py-2",
  pill: "flex-row items-center gap-1 h-7 px-2 rounded-full hover:bg-muted",
  menu: "w-64",
};
mount(() => {
  const value = signal<ComposerValue>([]),
    picked = signal("");
  return (
    <Window id="main" title="Composer context">
      <View class={classes.root}>
        <Composer
          oneLine={false}
          placeholder="What should we work on?"
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          shelves={
            <View class={classes.context}>
              <Select accessibilityLabel={labels.project} value="acme" items={[{ value: "acme", title: "acme" }]} />
              <BaseButton accessibilityLabel={labels.environment} class={classes.pill}>
                <View testID="context:icon">
                  <Icon name="Laptop" size="sm" tone="muted" />
                </View>
                <Text>Local</Text>
                <View testID="context:chevron">
                  <Icon name="ArrowDown01" size="xs" tone="muted" />
                </View>
              </BaseButton>
              <BaseButton accessibilityLabel={labels.agent} class={classes.pill}>
                <Icon name="AiBrain01" size="sm" tone="muted" />
                <Text>Coder</Text>
                <Icon name="ArrowDown01" size="xs" tone="muted" />
              </BaseButton>
            </View>
          }
          tools={
            <DropdownMenu
              class={classes.menu}
              trigger={
                <Button variant="ghost">
                  <Icon name="Add01" />
                  {labels.add}
                </Button>
              }
            >
              <DropdownMenuItem onPress={() => picked.set("files")}>Upload files</DropdownMenuItem>
              <DropdownMenuItem>Add photos</DropdownMenuItem>
              <DropdownMenuItem>Take a screenshot</DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem>From the workspace</DropdownMenuItem>
              <DropdownMenuItem>Mention</DropdownMenuItem>
              <DropdownMenuItem>Run a command</DropdownMenuItem>
            </DropdownMenu>
          }
        />
        <Text>{`Picked: ${picked()}`}</Text>
      </View>
    </Window>
  );
});
