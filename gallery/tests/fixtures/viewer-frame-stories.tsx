// Shared viewer frame stories expose semantic controls, toolbar groups and sibling positions.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
// The frame is the Rust one (agentui's composition), its tools and menu items the crate's too.
import { ViewerFrame, ViewerTool } from "agentui-nsh";
import { Button, Text, DropdownMenuItem, Icon } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-2", controls: "flex-row gap-2" };
mount(() => {
  const mode = signal("default"),
    result = signal("Ready");
  return (
    <Window id="main" title="Viewer frame stories">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Each of={["default", "groups", "siblings", "first", "empty", "deep"]}>
            {(name) => <Button onPress={() => mode.set(name())}>{name()}</Button>}
          </Each>
        </View>
        <ViewerFrame
          // agentui's DeepPath story: 320 points, where the folders above fold into a menu.
          class={mode() === "deep" ? "w-80" : undefined}
          name="notes.txt"
          path={
            mode() === "deep"
              ? ["var", "folders", "cache", "example-long-folder", "T"].map((label) => ({
                  label,
                  onSelect: () => result.set(label + " selected"),
                }))
              : [{ label: "acme", onSelect: () => result.set("Folder selected") }]
          }
          onBack={() => result.set("Back selected")}
          onAddToChat={mode() !== "empty" ? () => result.set("Added") : undefined}
          download={mode() !== "empty" ? () => result.set("Downloaded") : undefined}
          menu={mode() !== "empty" ? <DropdownMenuItem>Copy path</DropdownMenuItem> : undefined}
          tools={
            mode() === "groups" ? (
              <ViewerTool label="Wrap lines">
                <Icon name="TextWrap" />
              </ViewerTool>
            ) : undefined
          }
          facts={["Text", "1.2 KB"]}
          position={
            mode() === "siblings" ? { index: 3, count: 7 } : mode() === "first" ? { index: 1, count: 7 } : undefined
          }
          onPrevious={mode() === "siblings" ? () => result.set("Previous requested") : undefined}
          onNext={mode() === "siblings" || mode() === "first" ? () => result.set("Next requested") : undefined}
        >
          <Text>{result()}</Text>
        </ViewerFrame>
      </View>
    </Window>
  );
});
