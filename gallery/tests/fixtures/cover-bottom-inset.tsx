// Shell bottom chrome is inherited by CoverPage, with uncovered pane space deducted.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CoverPage, AgentApp, AgentAppDock } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { fill: "flex-1" };
mount(() => {
  const open = signal(false),
    raised = signal(false);
  return (
    <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
      <AgentApp sidebar={<View />} defaultOpen={false} systemInsets={{ bottom: 40 }}>
        <View class={classes.fill}>
          <Button onPress={() => open.set(true)}>Open cover</Button>
        </View>
        <AgentAppDock>
          <Text>Dock content</Text>
        </AgentAppDock>
        <CoverPage
          testID="bottom-cover"
          open={open()}
          onOpenChange={open.set}
          title="Cover"
          container={{ x: 0, y: 0, width: 1000, height: raised() ? 740 : 800 }}
          footer={<Button onPress={() => raised.set(!raised())}>Toggle raised pane</Button>}
        >
          <Text>Cover content</Text>
        </CoverPage>
      </AgentApp>
    </Window>
  );
});
