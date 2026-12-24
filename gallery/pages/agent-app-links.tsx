// Native link destinations route through the application, without external browser navigation.
import { signal, View } from "nsh";
import { Text } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppSidebar, AgentApp } from "agentui-nsh";
const classes = { frame: "h-96", content: "p-4" };
export const page: Page = {
  id: "agent-app-links",
  title: "Agent App Links",
  group: "components",
  render: () => {
    const destination = signal("No navigation");
    return (
      <View class={classes.frame}>
        <AgentApp
          minMainWidth={320}
          sidebar={
            <AgentAppSidebar
              projects={[{ id: "app", path: "~/code/app" }]}
              conversations={[{ id: "review", title: "Review example" }]}
              href={(target) =>
                target.project
                  ? `#/projects/${target.project}`
                  : target.conversation
                    ? `#/conversations/${target.conversation}`
                    : "#/conversations"
              }
              // A link's press is the app's to route (agentui's `onSelect` with `href`).
              onSelect={(target) =>
                destination.set(
                  target.project
                    ? `#/projects/${target.project}`
                    : target.conversation
                      ? `#/conversations/${target.conversation}`
                      : "#/conversations",
                )
              }
            />
          }
        >
          <View class={classes.content}>
            <Text>{destination()}</Text>
          </View>
        </AgentApp>
      </View>
    );
  },
};
