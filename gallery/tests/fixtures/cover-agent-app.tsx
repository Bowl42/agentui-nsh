// A caller measures the shell's main pane and gives that rectangle to CoverPage.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CoverPage, AgentApp } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const opened = signal(false),
    bounds = signal({ x: 0, y: 0, width: 0, height: 0 });
  return (
    <Window id="main" title="Cover in shell">
      <AgentApp minMainWidth={400} sidebar={<Text>Conversations</Text>}>
        <View
          testID="main-pane"
          class="flex-1"
          onLayout={(e) =>
            bounds.set({
              x: e.bounds.origin.x,
              y: e.bounds.origin.y,
              width: e.bounds.size.width,
              height: e.bounds.size.height,
            })
          }
          ref={(r) => {
            setTimeout(async () => {
              const m = await r.measure();
              if (m)
                bounds.set({
                  x: m.pagePosition.x,
                  y: m.pagePosition.y,
                  width: m.bounds.size.width,
                  height: m.bounds.size.height,
                });
            }, 0);
          }}
        >
          <Button onPress={() => opened.set(true)}>Add people</Button>
          <CoverPage testID="cover" open={opened()} onOpenChange={opened.set} container={bounds()} title="Add people">
            <Text>Teammate 1</Text>
          </CoverPage>
        </View>
      </AgentApp>
    </Window>
  );
});
