// Tooltip formatted content and shortcut use Rust Tooltip, Text, Kbd and SearchMark.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Kbd, Text, Tooltip } from "agentui-nsh/ui";
import { SearchMark } from "agentui-nsh";
const classes = { root: "p-16 gap-8 items-start", row: "flex-row items-center gap-2", stack: "gap-1" };
mount(() => (
  <Window id="main" title="Rich tooltips" defaultSize={{ width: 600, height: 500 }}>
    <View class={classes.root}>
      <Button
        testID="save"
        tooltip={
          <Tooltip
            content={
              <View class={classes.row}>
                <Text size="xs" weight="medium">
                  Save changes
                </Text>
                <Kbd>S</Kbd>
              </View>
            }
          />
        }
      >
        Save
      </Button>
      <Button
        testID="status"
        tooltip={
          <Tooltip
            content={
              <View class={classes.stack}>
                <Text size="xs" weight="semibold">
                  Running
                </Text>
                <Text size="xs" weight="medium" tone="muted">
                  Started 2 minutes ago
                </Text>
              </View>
            }
          />
        }
      >
        Status
      </Button>
      <Button
        testID="quote"
        tooltip={
          <Tooltip
            content={
              <View>
                <Text>
                  the <SearchMark>cache</SearchMark> key
                </Text>
                <Text tone="muted">From the answer</Text>
              </View>
            }
          />
        }
      >
        Quote
      </Button>
      <View testID="outside">
        <Text>Outside the hints</Text>
      </View>
    </View>
  </Window>
));
