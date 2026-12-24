// Keeps answer components mounted while the app stops two turns and reveals their footer.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, AgentTurnFooter, AgentTurnAction, AgentTurnRetry, AgentTurnMore, AgentTurnInfo } from "agentui-nsh";
import { Button, Text, DropdownMenuItem } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-8 gap-4";
mount(() => {
  const stopped = signal(false);
  let mounts = 0;
  function Answer(props: { id: string }) {
    mounts++;
    return (
      <Text testID={props.id}>
        {props.id === "steps-answer" ? "The first sample checks passed." : "The second sample checks passed."}
      </Text>
    );
  }
  const first = <Answer id="steps-answer" />,
    second = <Answer id="alone-answer" />;
  return (
    <Window id="stopped" title="Stopped footer">
      <View class={rootClass}>
        <Button onPress={() => stopped.set(true)}>Stop</Button>
        <AgentTurn
          id="steps"
          status={stopped() ? "stopped" : "running"}
          defaultFolds={{ "step:run": true }}
          parts={[
            { type: "tool", id: "step", kind: "command", status: "done", command: "acme check" },
            { type: "content", id: "step-answer-part", content: first },
          ]}
        />
        <AgentTurn
          id="alone"
          status={stopped() ? "stopped" : "running"}
          parts={[{ type: "content", id: "alone-answer-part", content: second }]}
        />
        <AgentTurnFooter
          testID="stopped-footer"
          running={!stopped()}
          actions={
            <>
              <AgentTurnAction testID="stopped-copy" label="Copy" icon="Copy01" />
              <AgentTurnRetry />
              <AgentTurnAction label="Branch from here" icon="GitBranch" />
              <AgentTurnMore>
                <DropdownMenuItem>Hide this turn</DropdownMenuItem>
              </AgentTurnMore>
            </>
          }
          info={
            <AgentTurnInfo
              testID="stopped-facts"
              facts={["Stopped by you", "12:06"]}
              details={<Text>Turn details</Text>}
            />
          }
        />
        <Text>{`${stopped() ? "Stopped" : "Running"}: ${mounts} mounts`}</Text>
      </View>
    </Window>
  );
});
