// Integrated new-chat screen uses the real composer and its project/execution context.
import { signal, View } from "nsh";
import {
  Composer,
  composerText,
  type ComposerValue,
  AgentAppSidebar,
  AgentApp,
  AgentAppHeader,
  AgentAppStart,
  ComposerContext,
  ComposerContextButton,
} from "agentui-nsh";
import { Icon, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { result: "px-4" };
/** Fictional new conversation; the caller owns the selected project and send result. */
export function ShellNewChat() {
  const value = signal<ComposerValue>([]),
    project = signal<string | null>("app"),
    sent = signal("");
  return (
    <AgentApp sidebar={<AgentAppSidebar projects={[{ id: "app", path: "~/code/app" }]} />}>
      <AgentAppHeader title="New conversation" />
      <AgentAppStart title="What should we work on?">
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={(next) => {
            sent.set(composerText(next));
            value.set([]);
          }}
          context={
            <ComposerContext
              started={false}
              projects={[
                { id: "app", path: "~/code/app" },
                { id: "docs", path: "~/code/docs" },
              ]}
              value={project()}
              onValueChange={project.set}
            >
              <ComposerContextButton accessibilityLabel="Runs on Local">
                <Icon name="Laptop" />
                Local
                <Icon name="ArrowDown01" />
              </ComposerContextButton>
              <ComposerContextButton accessibilityLabel="Agent: Coder">
                <Icon name="AiBrain01" />
                Coder
                <Icon name="ArrowDown01" />
              </ComposerContextButton>
            </ComposerContext>
          }
        />
      </AgentAppStart>
      <If when={sent()}>
        <View class={classes.result}>
          <Text>{sent()}</Text>
        </View>
      </If>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-new-chat",
  title: "New Chat Screen",
  group: "components",
  fill: true,
  render: ShellNewChat,
};
