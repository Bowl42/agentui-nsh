// Project facts reflow below their title on phone idiom; desktop keeps measured columns.
import { signal, View } from "nsh";
import { Button } from "agentui-nsh/ui";
import type { Page } from "../page";
import { AgentAppPage, AgentAppConversationList } from "agentui-nsh";
const classes = { root: "flex-1 min-h-0", controls: "flex-row gap-2", mark: "size-4 rounded-full bg-foreground" };
export function ProjectPhoneStories() {
  const mode = signal("Compact");
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Each of={["Compact", "Icons", "Marks", "Facts"]}>{(m) => <Button onPress={() => mode.set(m())}>{m()}</Button>}</Each>
      </View>
      <AgentAppPage title="Conversations">
        <AgentAppConversationList
          density={mode() === "Facts" ? "default" : "compact"}
          conversations={[
            {
              id: "one",
              title: "Review example",
              icon:
                mode() === "Icons" ? (
                  "BubbleChat"
                ) : mode() === "Marks" ? (
                  <View testID="brand-mark" class={classes.mark} />
                ) : undefined,
              meta: ["linux-box", "main", "$0.12", "2h"],
            },
            { id: "two", title: "Check example", meta: ["acme", null, "$1.50", "1h"] },
          ]}
          href={(t) => ("conversation" in t ? `/c/${t.conversation}` : undefined)}
        />
      </AgentAppPage>
    </View>
  );
}
export const page: Page = {
  id: "project-phone-stories",
  title: "Project Phone Stories",
  group: "components",
  fill: true,
  render: ProjectPhoneStories,
};
