// Destructive alert content inherits error ink while ordinary alerts retain normal text tones.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Alert, AlertTitle, AlertDescription, Icon, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4 w-112" };
mount(() => (
  <Window id="main" title="Alert colors" defaultSize={{ width: 600, height: 450 }}>
    <View class={classes.root}>
      <Alert variant="destructive">
        <Icon name="AlertCircle" />
        <AlertTitle>Something went wrong!</AlertTitle>
        <AlertDescription>Your session has expired. Please log in again.</AlertDescription>
      </Alert>
      <Alert variant="destructive">
        <AlertTitle>The tool call failed.</AlertTitle>
        <AlertDescription>Check the tool credentials and try again.</AlertDescription>
      </Alert>
      <Alert>
        <AlertTitle>Run finished</AlertTitle>
        <AlertDescription>The run completed successfully.</AlertDescription>
      </Alert>
      <Text tone="destructive">Error ink</Text>
      <Text>Normal ink</Text>
      <Text tone="muted">Muted ink</Text>
    </View>
  </Window>
));
