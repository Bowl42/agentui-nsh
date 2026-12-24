// All picker data is application-owned; sheet rows open real pickers after dismissing the parent sheet.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerSelect, ModelPicker, type ComposerTool, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = {
  options: "Options",
  add: "Add and settings",
  model: "Model",
  permissions: "Permissions",
  thinking: "Thinking",
  context: "Context",
  ask: "Ask first",
  full: "Full access",
  high: "High",
};
const extras = [
  "Add photos",
  "Take a screenshot",
  "From the workspace",
  "Mention",
  "Insert a snippet",
  "Use a secret",
  "Run a command",
];
const groups = [{ id: "acme", label: "acme", models: [{ id: "atlas", label: "Atlas" }] }];
mount(() => {
  const value = signal<ComposerValue>([]),
    permission = signal("ask"),
    permissionOpen = signal(false),
    modelOpen = signal(false),
    thinkingOpen = signal(false),
    line = signal(false),
    direct = signal(false);
  const permissions = [
    { value: "ask", label: labels.ask },
    { value: "full", label: labels.full },
  ];
  const rows = (): ComposerTool[] => [
    ...extras.map((label, index) => ({ id: `action-${index}`, label, icon: "Add01" as const, onPress: () => {} })),
    { id: "model", label: labels.model, value: "Atlas", icon: "Settings01", onPress: () => modelOpen.set(true) },
    {
      id: "permissions",
      label: labels.permissions,
      value: permission() === "ask" ? labels.ask : labels.full,
      icon: "Settings01",
      onPress: () => permissionOpen.set(true),
    },
    {
      id: "thinking",
      label: labels.thinking,
      value: labels.high,
      icon: "Settings01",
      onPress: () => thinkingOpen.set(true),
    },
    ...(direct()
      ? []
      : [
          {
            id: "context",
            label: labels.context,
            value: "76k of 200k",
            icon: "Settings01" as const,
            onPress: () => {},
          },
        ]),
  ];
  return (
    <Window id="main" title="Composer options">
      <View class="flex-1 p-4 gap-4">
        <Button onPress={() => line.set(true)}>Compact line</Button>
        <Button
          onPress={() => {
            line.set(true);
            direct.set(true);
          }}
        >
          Direct picker rows
        </Button>
        <View class="flex-1" />
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          oneLine={line()}
          foldTools
          labels={{ tools: line() ? labels.add : labels.options }}
          onAttach={() => {}}
          tools={<Text>Permissions: Ask first</Text>}
          pinned={
            <ModelPicker groups={groups} value="atlas" onValueChange={() => {}} labels={{ title: labels.model }} />
          }
          toolItems={line() ? rows() : rows().slice(7)}
        />
        <If when={permissionOpen()}>
          <ComposerSelect
            title={labels.permissions}
            items={permissions}
            value={permission()}
            onValueChange={permission.set}
            defaultOpen
            onOpenChange={permissionOpen.set}
          />
        </If>
        <If when={modelOpen()}>
          <ModelPicker
            groups={groups}
            value="atlas"
            onValueChange={() => {}}
            labels={{ title: labels.model }}
            defaultOpen
            onOpenChange={modelOpen.set}
          />
        </If>
        <If when={thinkingOpen()}>
          <ComposerSelect
            title={labels.thinking}
            items={[{ value: "high", label: labels.high }]}
            value="high"
            defaultOpen
            onOpenChange={thinkingOpen.set}
          />
        </If>
      </View>
    </Window>
  );
});
