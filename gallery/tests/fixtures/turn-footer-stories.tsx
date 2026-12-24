// Composes the real footer with a message column; controls expose quiet and compact states.
import { Clipboard, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  AgentTurnAction,
  AgentTurnFooter,
  AgentTurnInfo,
  AgentTurnFact,
  AgentTurnDetail,
  AgentTurnDetails,
  AgentTurnRetry,
  AgentTurnMore,
} from "agentui-nsh";
import { Button, DropdownMenuItem, DropdownMenuShortcut, Message, MessageContent, Text } from "agentui-nsh/ui";
const labels = {
  answer: "The example checks passed.",
  copy: "Copy",
  copied: "Copied as Markdown",
  quiet: "Quiet actions",
  narrow: "Narrow footer",
  branch: "Branch from here",
  time: "Saturday, Nov 8 · 12:04:03",
};
mount(() => {
  const quiet = signal(false),
    narrow = signal(false),
    copied = signal(false),
    retries = signal(0),
    alternatives = signal(0),
    hidden = signal(0);
  return (
    <Window id="main" title="Turn footer stories">
      <View class="p-8 gap-4">
        <Message class={narrow() ? "w-80" : "w-full"}>
          <MessageContent testID="column">
            <Text testID="answer">{labels.answer}</Text>
            <AgentTurnFooter
              testID="footer"
              visibility={quiet() ? "hover" : "always"}
              actions={
                <>
                  <AgentTurnAction
                    keepTooltipOnPress
                    testID="copy"
                    label={copied() ? labels.copied : labels.copy}
                    icon={copied() ? "Tick02" : "Copy01"}
                    onPress={async () => {
                      await Clipboard.writeText(labels.answer);
                      copied.set(true);
                    }}
                  />
                  <AgentTurnRetry testID="retry" onPress={() => retries.set(retries() + 1)}>
                    <DropdownMenuItem onPress={() => alternatives.set(alternatives() + 1)}>
                      Atlas lite
                      <DropdownMenuShortcut>Faster</DropdownMenuShortcut>
                    </DropdownMenuItem>
                  </AgentTurnRetry>
                  <AgentTurnAction optional label={labels.branch} icon="Add01" />
                  <AgentTurnMore testID="more">
                    <DropdownMenuItem onPress={() => hidden.set(hidden() + 1)}>Hide this turn</DropdownMenuItem>
                  </AgentTurnMore>
                </>
              }
              info={
                <AgentTurnInfo
                  testID="facts"
                  facts={[
                    "Atlas",
                    "48s",
                    <AgentTurnFact testID="time" tooltip={labels.time}>
                      12:04
                    </AgentTurnFact>,
                  ]}
                  details={
                    <>
                      <AgentTurnDetails>
                        <AgentTurnDetail label="Cost">$0.04</AgentTurnDetail>
                      </AgentTurnDetails>
                      <AgentTurnDetails label="Tokens" separated>
                        <AgentTurnDetail label="Input" note="12.0k cached">
                          18.2k
                        </AgentTurnDetail>
                      </AgentTurnDetails>
                    </>
                  }
                />
              }
            />
          </MessageContent>
        </Message>
        <Text testID="below">Next message</Text>
        <Button onPress={() => quiet.set(true)}>{labels.quiet}</Button>
        <Button onPress={() => narrow.set(true)}>{labels.narrow}</Button>
        <Text>{`Retries ${retries()}, alternatives ${alternatives()}, hidden ${hidden()}`}</Text>
      </View>
    </Window>
  );
});
