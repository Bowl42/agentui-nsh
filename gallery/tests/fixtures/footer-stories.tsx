// Composes native footer slots to measure source hidden-action and menu geometry.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurnFooter, AgentTurnAction, AgentTurnRetry, AgentTurnMore, AgentTurnInfo } from "agentui-nsh";
import { DropdownMenuItem, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-8 gap-6";
mount(() => (
  <Window id="footer-stories" title="Footer stories">
    <View class={rootClass}>
      <Text>Acme answer</Text>
      <AgentTurnFooter
        testID="footer"
        visibility="hover"
        actions={
          <>
            <AgentTurnAction label="Copy answer" icon="Copy01" />
            <AgentTurnAction label="Branch from here" icon="GitBranch" optional />
            <AgentTurnRetry>
              <DropdownMenuItem>Another setting</DropdownMenuItem>
            </AgentTurnRetry>
            <AgentTurnMore>
              <DropdownMenuItem>Hide this turn</DropdownMenuItem>
            </AgentTurnMore>
          </>
        }
        info={
          <AgentTurnInfo
            facts={["Acme model", "48s", "12:04"]}
            detailsLabel="Turn details"
            details={<Text>Acme usage</Text>}
          />
        }
      />
      <Text testID="next">Next user message</Text>
    </View>
  </Window>
));
