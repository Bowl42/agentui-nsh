// Integrated thread screen composes native conversation scrolling, a bounded code block and the real composer.
import { signal, View, platform } from "nsh";
import {
  AgentApp,
  AgentAppHeader,
  AgentAppDock,
  AgentAppPanels,
  AgentAppPanelTrigger,
  AgentAppPanelExpand,
  AgentAppPanelClose,
  AgentAppPanelTabBar,
  AgentAppSidebar,
  AgentAppRail,
  AgentAppRailItem,
  Browser,
  useBrowser,
  AgentTurn,
  Composer,
  type ComposerValue,
} from "agentui-nsh";
import { Text, MessageScroller, CodeBlock } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { column: "flex-1 min-h-0", message: "w-full max-w-196 self-center p-4 gap-4" };
export function ShellThreadScreen(
  props: {
    preview?: boolean;
    rail?: boolean;
    titlebar?: boolean;
    systemRow?: boolean;
    minTouchMainWidth?: number | false;
  } = {},
) {
  const value = signal<ComposerValue>([]);
  const open = signal(props.preview ?? false);
  const browser = useBrowser({
    defaultValue: {
      active: "preview",
      tabs: [
        {
          id: "preview",
          index: 0,
          pinned: true,
          pages: [
            {
              id: "preview",
              title: "Preview",
              location: "https://example.com/",
              content: {
                type: "web",
                url: "https://example.com/",
                html: '<!doctype html><html><head><title>acme</title><meta name="color-scheme" content="light dark"></head><body><h1>acme</h1><p>A fictional app preview.</p><button>Explore example</button></body></html>',
              },
            },
          ],
        },
        {
          id: "code",
          index: 0,
          pages: [
            {
              id: "code",
              title: "app.ts",
              content: { type: "code", code: "export const name = 'acme';", language: "ts" },
            },
          ],
        },
      ],
    },
  });
  return (
    <AgentApp
      {...(props.rail
        ? {
            get rail() {
              return (
                <AgentAppRail label="Areas">
                  <AgentAppRailItem label="Projects" icon="Folder01" current />
                  <AgentAppRailItem label="Settings" icon="Settings01" />
                </AgentAppRail>
              );
            },
          }
        : {})}
      minTouchMainWidth={props.minTouchMainWidth}
      titlebar={props.titlebar}
      titlebarInsets={props.systemRow ? { top: 8, end: 120, height: 52 } : undefined}
      defaultOpen={!props.preview}
      sidebar={
        <AgentAppSidebar
          projects={[{ id: "app", path: "~/code/app", count: 12 }]}
          conversations={[{ id: "review", title: "Review app", time: "now" }]}
          current={{ conversation: "review" }}
          onAddProject={() => {}}
          onNewConversation={() => {}}
          onSearch={() => {}}
        />
      }
    >
      <AgentAppPanels
        title="Preview"
        open={open()}
        onOpenChange={open.set}
        defaultSize={600}
        minSize={400}
        bar={false}
        panel={
          <Browser
            browser={browser}
            tabAppearance={props.titlebar ? "titlebar" : "line"}
            renderTabBar={(render) => <AgentAppPanelTabBar>{render()}</AgentAppPanelTabBar>}
            actions={
              <>
                <AgentAppPanelExpand />
                <AgentAppPanelClose />
              </>
            }
          />
        }
      >
        <AgentAppHeader
          title="Review app"
          project={{ id: "app", path: "~/code/app" }}
          actions={<AgentAppPanelTrigger />}
        />
        <View class={classes.column}>
          <MessageScroller
            testID="screen-conversation"
            each={["answer"]}
            keyExtractor={(id) => id}
            label="Conversation"
            initialPosition="start"
          >
            {() => (
              <View class={classes.message}>
                <Text size={platform.idiom === "phone" || platform.idiom === "pad" ? "base" : "sm"}>
                  Check the example configuration.
                </Text>
                <AgentTurn
                  id="answer"
                  status="done"
                  parts={[
                    {
                      type: "content",
                      id: "result",
                      content: (
                        <View role="group" accessibilityLabel="app.ts" testID="screen-code">
                          <CodeBlock value="export const name = 'acme';" language="ts" title="app.ts" />
                        </View>
                      ),
                    },
                  ]}
                />
              </View>
            )}
          </MessageScroller>
          <AgentAppDock>
            <Composer
              value={value()}
              onValueChange={value.set}
              onSubmit={() => value.set([])}
              voiceInput={{ onStart: async () => {}, onFinish: async () => "Example note" }}
            />
          </AgentAppDock>
        </View>
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-thread-screen",
  title: "Thread Screen",
  group: "components",
  fill: true,
  render: ShellThreadScreen,
};
