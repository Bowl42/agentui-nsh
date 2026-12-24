// Line and rule tabs plus mixed icon/text labels share native selection behavior.
// agentui's idiom: a tab list is named by aria-label (accessibilityLabel), a tab's icon is a child.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Icon, Tabs, TabsList, TabsTrigger, TabsContent, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", tabs: "w-96" };
mount(() => (
  <Window id="main" title="Tab variants" defaultSize={{ width: 650, height: 500 }}>
    <View class={classes.root}>
      {[false, true].map((rule) => (
        <Tabs defaultValue="Chat" class={classes.tabs}>
          <TabsList variant="line" rule={rule} accessibilityLabel={rule ? "Rule tabs" : "Line tabs"}>
            {["Chat", "Runs", "Tools"].map((value) => (
              <TabsTrigger testID={`${rule ? "rule" : "line"}-${value}`} value={value}>
                {value}
              </TabsTrigger>
            ))}
          </TabsList>
          {["Chat", "Runs", "Tools"].map((value) => (
            <TabsContent value={value}>
              <Text>{`${rule ? "Rule" : "Line"} ${value} panel`}</Text>
            </TabsContent>
          ))}
        </Tabs>
      ))}
      <Tabs defaultValue="preview">
        <TabsList accessibilityLabel="Icon tabs">
          <TabsTrigger testID="preview" value="preview">
            <Icon name="Browser" />
            Preview
          </TabsTrigger>
          <TabsTrigger testID="code" value="code">
            <Icon name="Code" />
            Code
          </TabsTrigger>
        </TabsList>
        <TabsContent value="code">
          <Text>Code panel</Text>
        </TabsContent>
      </Tabs>
    </View>
  </Window>
));
