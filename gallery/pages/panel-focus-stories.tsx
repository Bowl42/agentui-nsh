// Exercises externally opened native panes and their trigger/main focus destinations.
import { signal, View } from "nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppPanels, AgentAppPanelTrigger } from "agentui-nsh";
const classes = { content: "p-4 gap-3" };
export function PanelFocusStories() {
  const open = signal(false);
  const trigger = signal(true);
  const closes = signal(0);
  return (
    <AgentApp defaultOpen={false} sidebar={<AgentAppSidebar projects={[]} />}>
      <AgentAppPanels
        title="Files"
        open={open()}
        onOpenChange={(value) => {
          open.set(value);
          if (!value) closes.set(closes() + 1);
        }}
        panel={<Text>app.ts</Text>}
      >
        <AgentAppHeader
          title="A conversation"
          actions={
            <If when={trigger()}>
              <AgentAppPanelTrigger />
            </If>
          }
        />
        <View class={classes.content}>
          <Button onPress={() => open.set(true)}>Show the file</Button>
          <Button onPress={() => trigger.set(false)}>Remove trigger</Button>
          <Text>{`Closed: ${closes()}`}</Text>
        </View>
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "panel-focus-stories",
  title: "Panel Focus Stories",
  group: "components",
  fill: true,
  render: () => <PanelFocusStories />,
};
