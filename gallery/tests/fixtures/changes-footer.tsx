// Composes changes with footer facts, explicit controlled disclosure and quiet actions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  AgentTurnChangesProvider,
  AgentTurnChanges,
  AgentTurnChangesTrigger,
  AgentTurnSources,
  AgentTurnFooter,
  AgentTurnInfo,
  AgentTurnAction,
} from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const patch =
  "--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1 +1 @@\n-old\n+new\n--- /dev/null\n+++ b/src/sample.ts\n@@ -0,0 +1 @@\n+sample";
function App() {
  const expanded = signal(true);
  return (
    <Window id="changes" title="Changes">
      <View class={rootClass}>
        <Button>Before footer</Button>
        <AgentTurnSources
          sources={[
            { href: "https://example.com/guide" },
            { href: "https://www.acme.example.com/docs" },
            { href: "https://example.com/long/path", title: "Sample reference" },
            { href: "https://example.com/guide", title: <Text>Rich report</Text>, icon: <Text>R</Text> },
            { href: "https://example.com/guide", title: <Text>Second report</Text>, icon: <Text>S</Text> },
          ]}
        />
        <AgentTurnChangesProvider diff={patch} open={expanded()} onOpenChange={expanded.set}>
          <Text>Acme answer</Text>
          <AgentTurnChanges
            testID="controlled-card"
            onOpen={() => {}}
            labels={{ filesChanged: (n) => `${n} updated files`, status: (s: string) => `Status ${s}` }}
          />
          <AgentTurnFooter
            info={
              <AgentTurnInfo
                facts={["Acme model", "09:55"]}
                kept={
                  <AgentTurnChangesTrigger testID="controlled" labels={{ filesChanged: (n) => `${n} updated files` }} />
                }
              />
            }
          />
        </AgentTurnChangesProvider>
        <AgentTurnChangesProvider diff={patch}>
          <Text>Earlier answer</Text>
          <AgentTurnChanges testID="hover-card" />
          <AgentTurnFooter
            visibility="hover"
            actions={<AgentTurnAction testID="quiet-action" icon="Copy01" label="Copy earlier" />}
            info={<AgentTurnInfo facts={["09:54"]} kept={<AgentTurnChangesTrigger testID="hover" />} />}
          />
        </AgentTurnChangesProvider>
      </View>
    </Window>
  );
}
mount(App);
