// Gallery shows the native terminal viewer and its supported interaction states.
import { View, signal } from "nsh";
import { TerminalViewer } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
export const page: Page = {
  id: "terminal-viewer",
  title: "Terminal viewer",
  group: "components",
  render: () => {
    const message = signal("Ready");
    const sessions = signal([
      { id: "build", title: "Build", output: "$ build\nChecking acme…\nDone.\n", running: true },
      { id: "test", title: "Tests", output: "$ test\n3 checks passed\n", running: false },
    ]);
    return (
      <View class={frame}>
        <TerminalViewer
          sessions={sessions()}
          onStop={(session) => {
            sessions.set(sessions().map((item) => (item.id === session.id ? { ...item, running: false } : item)));
            message.set("Stopped");
          }}
          onClear={(session) =>
            sessions.set(sessions().map((item) => (item.id === session.id ? { ...item, output: "" } : item)))
          }
          onSendToChat={(session) => message.set(`Sent ${session.title}`)}
        />
        <Text>{message()}</Text>
      </View>
    );
  },
};
