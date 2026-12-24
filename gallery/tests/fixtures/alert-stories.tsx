// Alert source stories: three basic roles and wide/narrow two-action clearance.
// The narrow alert stacks its action by its own width (agentui's container query), not a prop.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Alert, AlertTitle, AlertDescription, AlertAction, Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", wide: "w-128", narrow: "w-80" };
mount(() => {
  const discarded = signal(0);
  return (
    <Window id="main" title="Alert stories" defaultSize={{ width: 800, height: 700 }}>
      <View class={classes.root}>
        <View testID="basic">
          <Alert>
            <AlertTitle>Your changes have been saved.</AlertTitle>
          </Alert>
          <Alert>
            <AlertTitle>Saved</AlertTitle>
            <AlertDescription>An alert with a title and a description.</AlertDescription>
          </Alert>
          <Alert>
            <AlertDescription>Description only.</AlertDescription>
          </Alert>
        </View>
        {[false, true].map((narrow) => (
          <Alert
            testID={narrow ? "narrow" : "wide"}
            variant="warning"
            role="group"
            accessibilityLiveRegion="polite"
            class={narrow ? classes.narrow : classes.wide}
          >
            <AlertTitle>{narrow ? "Narrow unsaved changes" : "Wide unsaved changes"}</AlertTitle>
            <AlertDescription>
              {narrow ? "Narrow edits are not saved yet." : "Wide edits are not saved yet."}
            </AlertDescription>
            <AlertAction>
              <Button
                testID={narrow ? "discard-narrow" : "discard-wide"}
                size="sm"
                variant="ghost"
                onPress={() => discarded.set(discarded() + 1)}
              >
                Discard
              </Button>
              <Button testID={narrow ? "save-narrow" : "save-wide"} size="sm" disabled>
                Save changes
              </Button>
            </AlertAction>
          </Alert>
        ))}
        <Text>Discarded: {discarded()}</Text>
      </View>
    </Window>
  );
});
