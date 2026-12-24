// Source footer disclosures with fabricated patches and long localized-width labels.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  AgentTurnChangesProvider,
  AgentTurnChanges,
  AgentTurnChangesTrigger,
  AgentTurnFooter,
  AgentTurnInfo,
  AgentTurnAction,
  AgentTurnRetry,
  AgentTurnMore,
} from "agentui-nsh";
import { Button, Text, DropdownMenuItem } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-8 gap-4", body: "gap-3" };
const one =
  "--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1,30 +1,30 @@\n" +
  Array.from({ length: 30 }, (_, i) => ` line ${i + 1}`).join("\n");
const several =
  "--- a/a.ts\n+++ b/a.ts\n@@ -1 +1 @@\n-old\n+new\n--- a/b.ts\n+++ b/b.ts\n@@ -1 +1 @@\n-old\n+new\n--- a/c.ts\n+++ b/c.ts\n@@ -1 +1 @@\n-old\n+new";
mount(() => {
  const single = signal(false),
    narrow = signal(false),
    changed = signal("none");
  return (
    <Window id="changes-footer" title="Changes in footer">
      <View class={classes.root}>
        <Button onPress={() => single.set(true)}>One file</Button>
        <Button onPress={() => narrow.set(true)}>Phone width</Button>
        <AgentTurnChangesProvider diff={single() ? one : several} onOpenChange={(value) => changed.set(String(value))}>
          <View class={classes.body} style={{ width: narrow() ? 358 : 700 }}>
            <Text testID="answer">The build now splits sample code once.</Text>
            <AgentTurnChanges testID="changes-card" lines={12} />
            <AgentTurnFooter
              testID="footer"
              actions={
                <>
                  <AgentTurnAction label="Copy" icon="Copy01" />
                  <AgentTurnRetry />
                  <AgentTurnMore>
                    <DropdownMenuItem>Hide this turn</DropdownMenuItem>
                  </AgentTurnMore>
                </>
              }
              info={
                <AgentTurnInfo
                  facts={["Atlas", "09:55"]}
                  kept={
                    <AgentTurnChangesTrigger
                      testID="changes"
                      labels={
                        narrow()
                          ? { filesChanged: (n) => `Changed ${n} files in this turn of the conversation` }
                          : undefined
                      }
                    />
                  }
                />
              }
            />
          </View>
        </AgentTurnChangesProvider>
        <Text>{`Changed: ${changed()}`}</Text>
      </View>
    </Window>
  );
});
