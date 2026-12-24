// Source named popovers, alignment and oversized content use native anchors and scroll.
// agentui's composition: the Trigger renders the Button, the Content holds the Title and
// Description that name and describe its dialog.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Popover, PopoverDescription, PopoverHeader, PopoverTitle, Button, Text } from "agentui-nsh/ui";
const classes = {
  root: "p-16 gap-8 items-center",
  wide: "w-240",
  trigger: "w-32 focus-visible:opacity-75",
  small: "w-40",
};
mount(() => (
  <Window id="main" title="Popover variants" defaultSize={{ width: 700, height: 420 }}>
    <View class={classes.root}>
      <Popover
        testID="basic"
        class="focus:opacity-75"
        sheetTitle={<Text>Run details</Text>}
        trigger={
          <Button testID="basic-trigger" class={classes.trigger}>
            Run details
          </Button>
        }
      >
        <PopoverHeader>
          <PopoverTitle>Run details</PopoverTitle>
          <PopoverDescription>Finished using three tools.</PopoverDescription>
        </PopoverHeader>
      </Popover>
      {(["start", "center", "end"] as const).map((align) => (
        <Popover
          testID={align}
          align={align}
          class={classes.small}
          trigger={
            <Button testID={`trigger:${align}`} class={classes.trigger}>
              {align}
            </Button>
          }
        >
          <PopoverTitle>{`Aligned ${align}`}</PopoverTitle>
        </Popover>
      ))}
      <Popover testID="large" class={classes.wide} trigger={<Button>Long notes</Button>}>
        <PopoverTitle>Long notes</PopoverTitle>
        {Array.from({ length: 50 }, (_, i) => (
          <Text>{`Note ${i + 1}: Review the workspace settings before continuing.`}</Text>
        ))}
      </Popover>
    </View>
  </Window>
));
