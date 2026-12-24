// Real shell window, composer and overlay destinations expose surface-relative inset geometry.
import { mount, signal, View, Keyboard } from "nsh";
import { Window } from "nsh/desktop";
import {
  Composer,
  CoverPage,
  type ComposerValue,
  AgentAppSidebar,
  AgentApp,
  AgentAppHeader,
  AgentAppDock,
  AgentAppPanels,
  AgentAppPanelExpand,
  AgentAppRail,
  AgentAppRailItem,
} from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { PhoneMetrics } from "./phone-metrics";
const classes = { fill: "flex-1" };
mount(() => {
  const hostInset = signal(false);
  const value = signal<ComposerValue>([]),
    cover = signal(false),
    panel = signal(false);
  return (
    <Window id="main" titleBar={{ style: "hidden" }}>
      <View class={classes.fill} style={{ paddingTop: hostInset() ? 59 : 0, paddingBottom: hostInset() ? 34 : 0 }}>
        <AgentApp
          rail={
            <AgentAppRail label="Areas">
              <AgentAppRailItem icon="BubbleChat" label="Chat" />
              <AgentAppRailItem icon="Folder01" label="Files" />
              <AgentAppRailItem icon="Settings01" label="Settings" />
            </AgentAppRail>
          }
          sidebar={
            <AgentAppSidebar
              header={<Text testID="sidebar-safe-heading">Acme workspace</Text>}
              projects={[]}
              conversations={[{ id: "sample", title: "Example conversation" }]}
              onSelect={() => {}}
            />
          }
        >
          <AgentAppPanels
            open={panel()}
            onOpenChange={panel.set}
            title="Preview"
            actions={<AgentAppPanelExpand />}
            panel={<Text>Panel body</Text>}
          >
            {/* agentui's composition: header, content, dock directly in the main area. */}
            <AgentAppHeader title="Example chat" />
            <View class={classes.fill}>
              <Button onPress={() => hostInset.set(!hostInset())}>Inset host</Button>
              <Button onPress={() => cover.set(true)}>Open cover</Button>
              <Button onPress={() => panel.set(true)}>Open panel</Button>
              <Button onPress={() => Keyboard.dismiss()}>Dismiss keyboard</Button>
            </View>
            <AgentAppDock>
              <Composer value={value()} onValueChange={value.set} onSubmit={() => {}} />
            </AgentAppDock>
          </AgentAppPanels>
          <CoverPage testID="safe-cover" title="Cover" open={cover()} onOpenChange={cover.set}>
            <Text>Cover body</Text>
          </CoverPage>
        </AgentApp>
      </View>
      <PhoneMetrics />
    </Window>
  );
});
