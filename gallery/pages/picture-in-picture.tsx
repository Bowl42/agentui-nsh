// In-pane preview fixture exercises follow, browsing, minimize, expansion and close.
import { signal, View } from "nsh";
import { PictureInPicture } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { stage: "relative h-96 border border-border", preview: "flex-1 items-center justify-center bg-muted" };
function Demo() {
  const active = signal("page");
  const opened = signal(true);
  const expanded = signal("");
  return (
    <Section title="Preview follows the active item">
      <Button onPress={() => active.set(active() === "page" ? "terminal" : "page")}>Move to another item</Button>
      <Button onPress={() => opened.set(true)}>Show preview</Button>
      <View class={classes.stage}>
        <PictureInPicture
          testID="pip"
          items={[
            {
              id: "page",
              title: "Example page",
              preview: (
                <View class={classes.preview}>
                  <Text>example.com</Text>
                </View>
              ),
            },
            {
              id: "terminal",
              title: "Example command",
              line: "Checking the app",
              status: "Running",
              form: "pill",
              preview: <Text>Example output</Text>,
            },
          ]}
          active={active()}
          open={opened()}
          onClose={() => opened.set(false)}
          onExpand={expanded.set}
        />
      </View>
      <Text>{expanded() ? `Expanded ${expanded()}` : "No expansion"}</Text>
    </Section>
  );
}
export const page: Page = { id: "picture-in-picture", title: "Picture in Picture", group: "components", render: Demo };
