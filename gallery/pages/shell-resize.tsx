// Native sidebar split demo keeps draft state while the app records the last dragged width.
import { signal, View } from "nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
export function ShellResize() {
  const size = signal(240);
  const compact = signal(false);
  return (
    <View class="flex-1 min-h-0">
      <AgentApp
        sidebar={<AgentAppSidebar projects={[{ id: "app", name: "app", path: "~/code/app" }]} />}
        onSidebarWidthChange={size.set}
        minMainWidth={compact() ? 1200 : 600}
      >
        <AgentAppHeader title="Example" />
        <View class="p-4 gap-2">
          <Button onPress={() => compact.set(!compact())}>{compact() ? "Dock navigation" : "Compact layout"}</Button>
          <Input accessibilityLabel="Main draft" />
          <Text>{`Saved width: ${Math.round(size())}`}</Text>
        </View>
      </AgentApp>
    </View>
  );
}
export const page: Page = {
  id: "shell-resize",
  title: "Shell Resize",
  group: "components",
  fill: true,
  render: () => <ShellResize />,
};
