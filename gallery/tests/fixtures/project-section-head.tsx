import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppProjectSection } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => (
  <Window id="project-section-head" title="Section head">
    <View class="p-6 gap-8 bg-background">
      <AgentAppProjectSection title="Models" description="1/32" action={<Button size="sm" onPress={() => {}}>Fetch</Button>}>
        <Text testID="body-a">sample-model</Text>
      </AgentAppProjectSection>
      <AgentAppProjectSection title="Notes">
        <Text testID="body-b">No notes</Text>
      </AgentAppProjectSection>
    </View>
  </Window>
));
