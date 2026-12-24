// Native titlebar fixtures retain header context, interactive titles and caller-supplied system row geometry.
import { signal, View } from "nsh";
import { Button, ButtonLink, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
const classes = { content: "p-4 gap-2", breadcrumb: "flex-row items-center gap-1" };
export function ShellTitlebar() {
  const mode = signal("Titlebar");
  const followed = signal(0);
  const back = signal(0);
  return (
    <AgentApp
      titlebar={
        mode() === "No titlebar"
          ? false
          : { back: { onClick: () => back.set(back() + 1) }, forward: { onClick: () => {}, disabled: true } }
      }
      titlebarInsets={
        mode() === "System row"
          ? { top: 8, end: 120, height: 52 }
          : mode() === "Inset"
            ? { inset: 80, height: 52 }
            : undefined
      }
      sidebar={<AgentAppSidebar projects={[]} />}
    >
      <AgentAppHeader
        title={
          <View class={classes.breadcrumb}>
            <Text>Settings /</Text>
            <ButtonLink variant="link" href="#models" openWith="app" onOpen={() => followed.set(followed() + 1)}>
              Models
            </ButtonLink>
            <Text>/ Example</Text>
          </View>
        }
      />
      <View class={classes.content}>
        <Text>{`Back: ${back()} · Followed: ${followed()}`}</Text>
        <Each of={["Titlebar", "System row", "Inset", "No titlebar"]}>
          {(name) => <Button onPress={() => mode.set(name())}>{name()}</Button>}
        </Each>
      </View>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-titlebar",
  title: "Shell Titlebar",
  group: "components",
  fill: true,
  render: () => <ShellTitlebar />,
};
