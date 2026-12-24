// Alert icon slots and status variants keep body text neutral, including long content.
// agentui's composition: the icon is the first child, the action an AlertAction child.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Alert, AlertTitle, AlertDescription, AlertAction, Button, Icon, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-112" };
mount(() => {
  const saved = signal(0);
  return (
    <Window id="main" title="Alert variants" defaultSize={{ width: 600, height: 800 }}>
      <View class={classes.root}>
        <Alert testID="icon-title">
          <Icon name="AlertCircle" />
          <AlertTitle>Run finished</AlertTitle>
        </Alert>
        <Alert testID="icon-description">
          <Icon name="AlertCircle" />
          <AlertDescription>Description without a title.</AlertDescription>
        </Alert>
        <Alert testID="icon-long">
          <Icon name="AlertCircle" />
          <AlertTitle>
            A long alert title wraps across multiple lines while keeping room for its leading icon.
          </AlertTitle>
          <AlertDescription>
            Detailed information remains below the title and inside the alert boundary, even with a narrow available
            width.
          </AlertDescription>
        </Alert>
        {(["success", "warning", "info"] as const).map((variant) => (
          <Alert variant={variant} testID={`status-${variant}`}>
            <Icon name="AlertCircle" />
            <AlertTitle>{`${variant} title`}</AlertTitle>
            <AlertDescription>{`${variant} description`}</AlertDescription>
          </Alert>
        ))}
        <Alert variant="warning" role="group" accessibilityLiveRegion="polite" testID="unsaved">
          <Icon name="AlertCircle" />
          <AlertTitle>Unsaved changes</AlertTitle>
          <AlertDescription>Your edits are not saved.</AlertDescription>
          <AlertAction>
            <Button size="xs" onPress={() => saved.set(saved() + 1)}>
              Save
            </Button>
          </AlertAction>
        </Alert>
        <Text>Normal ink</Text>
        <Text tone="muted">Muted ink</Text>
        <Text tone="warning">Warning ink</Text>
        <Text>Saved: {saved()}</Text>
      </View>
    </Window>
  );
});
