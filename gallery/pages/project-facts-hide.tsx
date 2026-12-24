// Source ProjectPageFactsHide measures the list, leaving room for scrollbars in its page column.
import { signal, View } from "nsh";
import { Button } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppProject, AgentAppConversations, AgentAppConversationList } from "agentui-nsh";
const classes = { root: "flex-1", controls: "flex-row gap-2", page: "flex-1" };
const rows = [
  { id: "first", title: "Review example", meta: ["desktop", "fix/example", "$12.40", "1d"] },
  { id: "second", title: "Check example", meta: ["linux-box", "main", "$0.20", "2d"] },
];
export function ProjectFactsHideStory() {
  const width = signal(784),
    unassigned = signal(false);
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Button onPress={() => width.set(784)}>Middle</Button>
        <Button onPress={() => width.set(640)}>Narrow</Button>
        <Button onPress={() => width.set(960)}>Wide</Button>
        <Button onPress={() => unassigned.set(!unassigned())}>Toggle unassigned</Button>
      </View>
      <View class={classes.page} style={{ width: width() }}>
        <If
          when={width() <= 784}
          else={
            <AgentAppConversationList
              conversations={rows}
              metaAlign={["start", "start", "end", "end"]}
              metaHideBelow={["2xl", "3xl"]}
            />
          }
        >
          <If
            when={unassigned()}
            else={
              <AgentAppProject
                project={{ id: "app", path: "~/code/app" }}
                conversations={rows}
                metaAlign={["start", "start", "end", "end"]}
                metaHideBelow={["2xl", "3xl"]}
              />
            }
          >
            <AgentAppConversations
              conversations={rows}
              metaAlign={["start", "start", "end", "end"]}
              metaHideBelow={["2xl", "3xl"]}
            />
          </If>
        </If>
      </View>
    </View>
  );
}
export const page: Page = {
  id: "project-facts-hide",
  title: "Project Facts Hide",
  group: "components",
  render: ProjectFactsHideStory,
};
