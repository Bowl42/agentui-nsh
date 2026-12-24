// Integrated running thread keeps an actionable request inside the work clip and a live composer below it.
import { signal, View, platform } from "nsh";
import {
  AgentTurn,
  AgentRequest,
  AgentRequestDescription,
  Composer,
  type ComposerValue,
  type AgentRequestDecision,
  AgentAppSidebar,
  AgentApp,
  AgentAppHeader,
  AgentAppDock,
} from "agentui-nsh";
import { Text, CodeBlock, Alert, AlertDescription, AlertTitle, Icon, MessageScroller } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = {
  column: "flex-1 min-h-0",
  message: "w-full max-w-196 self-center p-4",
  clip: "overflow-hidden p-2",
  content: "gap-3",
  // The request puts its content past its icon (agentui's column), so the body adds no inset of its own.
  requestBody: "gap-3",
  command: "bg-sidebar",
  warning: "gap-2.5",
  reference: "h-px bg-sidebar",
};
export function ShellRunningScreen() {
  const value = signal<ComposerValue>([]),
    decision = signal<AgentRequestDecision | undefined>(undefined);
  const phone = platform.idiom === "phone";
  return (
    <AgentApp sidebar={<AgentAppSidebar projects={[{ id: "app", path: "~/code/app" }]} />}>
      <AgentAppHeader title="Review app" />
      <View class={classes.column}>
        <MessageScroller each={["running"]} keyExtractor={(id) => id} label="Conversation" initialPosition="start">
          {() => (
            <View class={classes.message}>
              <View class={classes.clip} testID="screen-work-clip">
                <AgentTurn
                  id="running"
                  status="running"
                  parts={[
                    { type: "tool", id: "check", kind: "command", command: "node check.js", status: "waiting" },
                    {
                      type: "content",
                      id: "request",
                      content: (
                        <View class={classes.content}>
                          <AgentRequest
                            title="Allow the example command?"
                            icon="SecurityCheck"
                            testID="screen-request"
                            decision={decision()}
                            actions={[
                              {
                                label: "Deny",
                                variant: "outline",
                                onPress: () => decision.set({ summary: "Denied example command" }),
                              },
                              {
                                label: "Allow once",
                                onPress: () => decision.set({ summary: "Allowed example command" }),
                              },
                            ]}
                          >
                            <View class={classes.requestBody}>
                              <AgentRequestDescription>
                                The example command checks the local sample.
                              </AgentRequestDescription>
                              <CodeBlock
                                testID="screen-command"
                                value="node check.js"
                                showHeader={false}
                                class={classes.command}
                              />
                            </View>
                          </AgentRequest>
                          <If when={!phone}>
                            <Alert class={classes.warning}>
                              <Icon name="Alert02" />
                              <AlertTitle>
                                <Text size="2sm" weight="medium">
                                  Two example files were skipped.
                                </Text>
                              </AlertTitle>
                              <AlertDescription>
                                <Text size="2sm" tone="muted">
                                  Review the sample configuration before continuing.
                                </Text>
                              </AlertDescription>
                            </Alert>
                          </If>
                        </View>
                      ),
                    },
                  ]}
                />
              </View>
            </View>
          )}
        </MessageScroller>
        <View class={classes.reference} testID="screen-sidebar-color" />
        <AgentAppDock>
          <Composer
            value={value()}
            onValueChange={value.set}
            status="running"
            onSubmit={() => value.set([])}
            onStop={() => {}}
          />
        </AgentAppDock>
      </View>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-running-screen",
  title: "Running Screen",
  group: "components",
  fill: true,
  render: ShellRunningScreen,
};
