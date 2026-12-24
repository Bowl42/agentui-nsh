// Shows native turn actions, retry/menu separation, details and compact footer facts.
import { signal } from "nsh";
import {
  AgentTurnAction,
  AgentTurnDetail,
  AgentTurnDetails,
  AgentTurnFact,
  AgentTurnFooter,
  AgentTurnInfo,
  AgentTurnMore,
  AgentTurnRetry,
} from "agentui-nsh";
import { Button, DropdownMenuItem, Text } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
const classes = { narrow: "w-80" };
function Examples() {
  const retries = signal(0);
  const alternatives = signal(0);
  const hidden = signal(0);
  const running = signal(true);
  const actions = () => (
    <>
      <AgentTurnAction label="Copy example" icon="Copy01" />
      <AgentTurnRetry onPress={() => retries.set(retries() + 1)}>
        <DropdownMenuItem onPress={() => alternatives.set(alternatives() + 1)}>Try another setting</DropdownMenuItem>
      </AgentTurnRetry>
      <AgentTurnAction optional label="Branch from here" icon="Add01" />
      <AgentTurnMore>
        <DropdownMenuItem onPress={() => hidden.set(hidden() + 1)}>Hide this turn</DropdownMenuItem>
      </AgentTurnMore>
    </>
  );
  const info = () => (
    <AgentTurnInfo
      testID="footer:details"
      facts={["Example model", "48s", <AgentTurnFact tooltip="Example date at 12:04">12:04</AgentTurnFact>]}
      details={
        <>
          <AgentTurnDetails label="This turn">
            <AgentTurnDetail label="Took" note="9 steps">
              48s
            </AgentTurnDetail>
          </AgentTurnDetails>
          <AgentTurnDetails label="Tokens" separated>
            <AgentTurnDetail label="Input" note="12k cached">
              18k
            </AgentTurnDetail>
            <AgentTurnDetail label="Output">1k</AgentTurnDetail>
          </AgentTurnDetails>
        </>
      }
    />
  );
  return (
    <>
      <Section title="Ended turn">
        <Text>The example answer is ready.</Text>
        <AgentTurnFooter actions={actions()} info={info()} />
        <Text>{`Retries ${retries()}, alternatives ${alternatives()}, hidden ${hidden()}`}</Text>
      </Section>
      <Section title="Narrow">
        <AgentTurnFooter
          class={classes.narrow}
          actions={
            <>
              <AgentTurnAction label="Narrow copy" icon="Copy01" />
              <AgentTurnAction optional label="Narrow optional" icon="Add01" />
              <AgentTurnRetry labels={{ retry: "Narrow retry", more: "Narrow options" }}>
                <DropdownMenuItem>Another setting</DropdownMenuItem>
              </AgentTurnRetry>
            </>
          }
          info={<AgentTurnInfo facts={["Hidden model", "12:06"]} />}
        />
      </Section>
      <Section title="While running">
        <Button testID="footer:stop" onPress={() => running.set(false)}>
          Stop
        </Button>
        <AgentTurnFooter
          running={running()}
          actions={<AgentTurnAction label="Retry stopped turn" icon="Refresh" />}
          info={<AgentTurnInfo facts={["Stopped by you", "12:06"]} />}
        />
      </Section>
      <Section title="Hover actions">
        <AgentTurnFooter
          visibility="hover"
          actions={<AgentTurnAction label="Quiet copy" icon="Copy01" />}
          info={<AgentTurnInfo facts={["Facts stay visible"]} />}
        />
      </Section>
    </>
  );
}
export const page: Page = {
  id: "agent-turn-footer",
  title: "Agent turn footer",
  group: "components",
  render: () => <Examples />,
};
