// Tooltip side, long-content, disabled-wrapper and named-trigger stories.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Link } from "nsh/base";
import { Button, IconButton, Text, Tooltip } from "agentui-nsh/ui";
const classes = { root: "flex-1 items-center justify-center gap-4", row: "flex-row gap-4" };
mount(() => (
  <Window id="main" title="Tooltip stories" defaultSize={{ width: 1000, height: 800 }}>
    <View class={classes.root}>
      <IconButton
        testID="info"
        icon="InformationCircle"
        label="Info"
        focusStyle={{ opacity: 0.75 }}
        tooltip={<Tooltip>Additional information</Tooltip>}
      />
      <Link
        testID="link"
        href="https://example.com"
        accessibilityLabel="Learn more"
        focusStyle={{ opacity: 0.75 }}
        tooltip={<Tooltip>Read the documentation</Tooltip>}
      >
        <Text>Learn more</Text>
      </Link>
      <View class={classes.row}>
        {(["top", "bottom", "left", "right"] as const).map((side) => (
          <Button testID={`trigger:${side}`} tooltip={<Tooltip placement={side}>{`Tooltip on ${side}`}</Tooltip>}>
            {side}
          </Button>
        ))}
      </View>
      <Button
        testID="long"
        tooltip={
          <Tooltip testID="long-hint">
            Older messages are summarised once the conversation passes the model limit. Pin a message to keep it
            verbatim.
          </Tooltip>
        }
      >
        Context window
      </Button>
      <View testID="disabled-wrapper" tooltip={<Tooltip>Deploying is unavailable on this plan</Tooltip>}>
        <Button disabled>Deploy</Button>
      </View>
      <Text testID="outside">Hints</Text>
    </View>
  </Window>
));
