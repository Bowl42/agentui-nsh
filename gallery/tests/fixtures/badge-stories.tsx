// Compact badge story geometry, including icon edge padding and constrained long labels.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Badge, Icon, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", wrap: "self-start", long: "max-w-48", dot: "size-2 rounded-full bg-success" };
mount(() => (
  <Window id="main" title="Badge stories" defaultSize={{ width: 500, height: 400 }}>
    <View class={classes.root}>
      <View testID="plain" class={classes.wrap}>
        <Badge>Default badge</Badge>
      </View>
      <View testID="start" class={classes.wrap}>
        <Badge>
          <Icon name="Tick02" size="xs" tone="primary-foreground" />
          Leading icon
        </Badge>
      </View>
      <View testID="dot" class={classes.wrap}>
        <Badge variant="secondary">
          <View testID="dot-mark" class={classes.dot} />8
        </Badge>
      </View>
      <View testID="end" class={classes.wrap}>
        <Badge>
          Trailing icon
          <Icon name="ArrowRight01" size="xs" tone="primary-foreground" />
        </Badge>
      </View>
      <View testID="long" class={classes.wrap}>
        <Badge variant="secondary" class={classes.long}>
          A long status description that is truncated
        </Badge>
      </View>
      <View testID="success" class={classes.wrap}>
        <Badge variant="success">Valid</Badge>
      </View>
      <Text tone="success">Success ink</Text>
      <Badge variant="warning" onPress={() => {}} accessibilityLabel="Checking">
        Checking
      </Badge>
    </View>
  </Window>
));
