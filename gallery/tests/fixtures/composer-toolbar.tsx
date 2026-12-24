// Caller-owned controls choose their full, compact and folded representations.
import { mount, signal, View } from "nsh";
import { Button as ToolButton } from "nsh/base";
import { Window } from "nsh/desktop";
import { Composer, ComposerSelect, UsageMeterBreakdown } from "agentui-nsh";
import { Button, Icon, Text } from "agentui-nsh/ui";
const labels = {
  title: "Responsive tools",
  prompt: "Message",
  options: "Options",
  permission: "Permissions: Ask first",
  endpoint: "Endpoint: Pro 48%",
  model: "Model: Atlas",
  reason: "Waiting for 1 upload",
  compact: "Compact now",
};
mount(() => {
  const width = signal(760),
    crowded = signal(false),
    keep = signal(false);
  return (
    <Window id="main" title={labels.title}>
      <View class="flex-1 p-4 gap-4">
        <View class="flex-row gap-2">
          <Each of={[900, 880, 760, 560, 440, 384, 360]}>
            {(value) => <Button onPress={() => width.set(value())}>{String(value())}</Button>}
          </Each>
          <Button onPress={() => crowded.set(!crowded())}>Crowded</Button>
          <Button onPress={() => keep.set(!keep())}>Keep meters</Button>
        </View>
        <View class="flex-1" />
        <View style={{ width: width() }}>
          <Composer
            oneLine={false}
            value={[labels.prompt]}
            onValueChange={() => {}}
            onSubmit={() => {}}
            onAttach={() => {}}
            voice={
              <ToolButton class="size-8 items-center justify-center" accessibilityLabel="Voice input">
                <Icon name="Mic01" size="sm" />
              </ToolButton>
            }
            submitDisabled
            submitReason={labels.reason}
            labels={{ tools: labels.options }}
            toolItems={[
              {
                id: "permission",
                label: labels.permission,
                content: (
                  <ComposerSelect
                    title="Permissions"
                    value="ask"
                    items={[
                      { value: "ask", label: "Ask first" },
                      { value: "full", label: "Full access" },
                    ]}
                  />
                ),
              },
            ]}
            renderToolbar={(layout) => (
              <>
                <If when={!layout.folded || (keep() && layout.level < 2)}>
                  <ToolButton
                    testID="permissions"
                    class="h-8 px-2 flex-row items-center gap-1 shrink-0"
                    accessibilityLabel={labels.permission}
                  >
                    <Icon name="Settings01" size="sm" />
                    <If when={!layout.compact}>
                      <Text testID="permission-label">Ask first</Text>
                    </If>
                  </ToolButton>
                </If>
                <If when={crowded()}>
                  <ToolButton testID="account" class="h-8 px-2 flex-row items-center gap-1 shrink-0">
                    <Text>acme · Subscription</Text>
                  </ToolButton>
                </If>
                <ToolButton
                  testID="model"
                  class="h-8 px-2 flex-row items-center gap-1 shrink-0"
                  accessibilityLabel={labels.model}
                >
                  <Text>Atlas 5.5</Text>
                  <If when={!layout.folded}>
                    <Text testID="effort">· High</Text>
                  </If>
                </ToolButton>
                <If when={keep()}>
                  <ToolButton
                    testID="endpoint"
                    class="h-8 px-2 flex-row items-center gap-1 shrink-0"
                    accessibilityLabel={labels.endpoint}
                  >
                    <Icon name="Settings01" size="sm" />
                    <If when={!layout.compact}>
                      <Text>Pro</Text>
                    </If>
                    <Text>48%</Text>
                  </ToolButton>
                </If>
                <If when={!layout.folded || keep()}>
                  <UsageMeterBreakdown
                    testID="meter"
                    variant="bar"
                    graphicClass="w-6 h-1"
                    label="Context"
                    value={40}
                    valueText={layout.compact && !keep() ? "" : "40%"}
                    actions={[{ label: labels.compact, onClick: () => {} }]}
                  >
                    <If when={!layout.compact || keep()}>
                      <Text testID="meter-value">40%</Text>
                    </If>
                  </UsageMeterBreakdown>
                </If>
                <If when={layout.showHint}>
                  <Text testID="hint" size="xs" tone="muted">
                    {labels.reason}
                  </Text>
                </If>
              </>
            )}
          />
        </View>
      </View>
    </Window>
  );
});
