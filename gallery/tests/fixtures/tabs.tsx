// Fixture composing display wrappers for agentui behavior checks.
import { mount, View } from "nsh";
import { Button, Tabs, TabsList, TabsTrigger, TabsContent, Text } from "agentui-nsh/ui";
mount(() => {
  return (
    <View>
      {/* A TSX ref on a Rust component is not its view: the keyboard moves on from this button. */}
      <Button>Focus tabs</Button>
      <Tabs defaultValue="first">
        <TabsList accessibilityLabel="Example tabs">
          <TabsTrigger value="first">First</TabsTrigger>
          <TabsTrigger value="disabled" disabled>
            Disabled
          </TabsTrigger>
          <TabsTrigger value="last">Last</TabsTrigger>
        </TabsList>
        <TabsContent value="first">
          <Text>First panel</Text>
        </TabsContent>
        <TabsContent value="last">
          <Text>Last panel</Text>
        </TabsContent>
      </Tabs>
    </View>
  );
});
