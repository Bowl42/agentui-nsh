// Caller-owned native tabs in a page slot; its first word shares the page's start edge.
import { View } from "nsh";
import { AgentAppPage } from "agentui-nsh";
import { Text, Tabs, TabsList, TabsTrigger, TabsContent } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { root: "flex-1 min-h-0" };
export function PageTabsStories() {
  return (
    <View class={classes.root}>
      <Tabs defaultValue="keys" class={classes.root}>
        <AgentAppPage
          title="Settings"
          tabs={
            <TabsList variant="line" rule accessibilityLabel="Settings views">
              <TabsTrigger value="keys">Keys</TabsTrigger>
              <TabsTrigger value="usage">Usage</TabsTrigger>
            </TabsList>
          }
        >
          <TabsContent value="keys">
            <Text>Two keys</Text>
          </TabsContent>
          <TabsContent value="usage">
            <Text>No usage yet</Text>
          </TabsContent>
        </AgentAppPage>
      </Tabs>
    </View>
  );
}
export const page: Page = {
  id: "page-tabs-stories",
  title: "Page Tabs Stories",
  group: "components",
  fill: true,
  render: PageTabsStories,
};
