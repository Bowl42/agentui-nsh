// Terminal session actions keep process ownership with the caller; the fixture only feeds output bytes.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import type { TerminalRef } from "nsh/base";
import { TerminalViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  let terminal: TerminalRef | undefined;
  const events = signal<string[]>([]),
    dump = signal("");
  const sessions = [
    { id: "dev", title: "dev", output: "Cannot find module './plans'\n", running: true, status: "Running · 12m" },
    { id: "test", title: "test", output: "412 passed\n", status: "Exited 0 · 38s" },
  ];
  return (
    <Window id="main" title="Terminal sessions">
      <View class="flex-1">
        <Button
          onPress={() => {
            void terminal?.text().then((text) => dump.set(text));
          }}
        >
          Read output
        </Button>
        <TerminalViewer
          sessions={sessions}
          terminalRef={(ref) => {
            terminal = ref;
          }}
          onStop={(s) => events.set([...events(), `stop ${s.id}`])}
          onClear={(s) => events.set([...events(), `clear ${s.id}`])}
          onSendToChat={(s) => events.set([...events(), `send ${s.id}`])}
          onNew={() => events.set([...events(), "new"])}
        />
        <Text testID="terminal-events">{events().join(",")}</Text>
        <Text class="h-8 overflow-hidden" testID="terminal-dump">
          {dump()}
        </Text>
      </View>
    </Window>
  );
});
