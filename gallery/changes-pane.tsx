// Caller-owned review pane uses the shared diff parser and native text/scroll controls.
// Source line gutters and touch headers are composed here; no native DiffView internals are changed.
import { platform, signal, View } from "nsh";
import { Button as NativeButton, Tabs as NativeTabs, Tab } from "nsh/base";
import { parseUnifiedDiff, AgentAppPanelClose, AgentAppPanelExpand } from "agentui-nsh";
import { Text, ScrollArea, IconButton } from "agentui-nsh/ui";
const classes = {
  root: "flex-1 min-h-0",
  touchTop: "h-13",
  touchClose: "size-11",
  top: "h-12 flex-row items-center px-1 gap-1",
  tabs: "h-9 flex-row flex-1 min-w-0",
  tab: "h-9 px-3 items-center justify-center selected:bg-muted rounded-(--radius-md)",
  phoneTab: "flex-1 px-1",
  controls: "flex-row items-center",
  files: "flex-row gap-2 px-3 py-2",
  file: "h-8 px-2 flex-row gap-1 items-center rounded-(--radius-md) selected:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50",
  scroll: "flex-1 min-h-0",
  header: "h-10 px-3 flex-row items-center justify-between",
  line: "h-5 flex-row items-center",
  number: "w-9 text-end shrink-0",
  desktopCode: "ps-[38px]",
  touchCode: "ps-9",
  phoneCode: "ps-8",
  added: "bg-muted",
  removed: "bg-muted/50",
  hunk: "h-5 bg-sidebar",
  bar: "p-3 flex-row gap-2 items-center border-t border-border",
  action:
    "h-11 flex-1 items-center justify-center rounded-(--radius-lg) border border-border hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50",
  keep: "bg-primary text-primary-foreground",
  status: "flex-1",
};
const patch = [
  "--- a/app.ts",
  "+++ b/app.ts",
  "@@ -1,2 +1,2 @@",
  " export const version = 1;",
  "-export const name = 'example';",
  "+export const name = 'acme';",
  "--- a/package.json",
  "+++ b/package.json",
  "@@ -1,2 +1,2 @@",
  " {",
  '-  "name": "example"',
  '+  "name": "acme"',
].join("\n");
const files = parseUnifiedDiff(patch);
/** Small caller review UI; Keep/Undo report local intent and do not write repository files. */
export function ChangesPane(props: { /** Caller closes its review pane. */ onClose: () => void }) {
  const touch = platform.idiom === "phone" || platform.idiom === "pad";
  const phone = platform.idiom === "phone";
  const selected = signal(0);
  const tab = signal("Changes");
  const result = signal("");
  return (
    <View class={classes.root} testID="changes-pane">
      <View class={`${classes.top} ${touch ? classes.touchTop : ""}`} testID="changes-top">
        <NativeTabs class={classes.tabs} accessibilityLabel="Review tabs" testID="changes-tabs">
          <Each of={["Changes", "Files"]}>
            {(name) => (
              <Tab
                selected={tab() === name()}
                onPress={() => tab.set(name())}
                class={`${classes.tab} ${phone ? classes.phoneTab : ""}`}
              >
                <Text size={phone ? "md" : "2sm"}>{name()}</Text>
              </Tab>
            )}
          </Each>
        </NativeTabs>
        <View class={classes.controls} testID="changes-controls">
          <AgentAppPanelExpand />
          <If when={touch} else={<AgentAppPanelClose />}>
            <IconButton label="Close panel" icon="Cancel01" class={classes.touchClose} onPress={props.onClose} />
          </If>
        </View>
      </View>
      <View class={classes.files} role="group" accessibilityLabel="Changed files">
        <Each of={files}>
          {(file, index) => (
            <NativeButton
              class={classes.file}
              accessibilityLabel={file().name}
              accessibilityState={{ selected: selected() === index() }}
              onPress={() => selected.set(index())}
            >
              <Text size={phone ? "md" : "sm"}>{file().name}</Text>
              <Text size="xs" tone="muted">
                M
              </Text>
            </NativeButton>
          )}
        </Each>
      </View>
      <ScrollArea class={classes.scroll}>
        <View testID="changes-selected" role="group" accessibilityLabel={`Selected file: ${files[selected()]!.name}`}>
          <If when={touch}>
            <View class={classes.header} testID="changes-file-header">
              <Text size="sm">{files[selected()]!.name}</Text>
              <Text size="xs" tone="muted">
                Unified
              </Text>
            </View>
          </If>
          <Each of={files[selected()]!.hunks}>
            {(hunk) => (
              <View>
                <If when={!touch}>
                  <View class={classes.hunk} testID="changes-hunk">
                    <Text size="xs" mono tone="muted">
                      {hunk().header}
                    </Text>
                  </View>
                </If>
                <Each of={hunk().lines}>
                  {(line, index) => (
                    <View
                      testID={`changes-line:${index()}`}
                      class={`${classes.line} ${line().type === "added" ? classes.added : line().type === "removed" ? classes.removed : ""}`}
                    >
                      <If when={!touch}>
                        <Text class={classes.number} size="xs" mono tone="subtle" testID={`changes-number:${index()}`}>
                          {String(line().newLine ?? line().oldLine ?? "")}
                        </Text>
                      </If>
                      <View class={touch ? (phone ? classes.phoneCode : classes.touchCode) : classes.desktopCode}>
                        <Text size="2sm" mono testID={`changes-code:${index()}`}>
                          {line().text}
                        </Text>
                      </View>
                    </View>
                  )}
                </Each>
              </View>
            )}
          </Each>
        </View>
      </ScrollArea>
      <View class={classes.bar} testID="changes-actions">
        <If when={!touch}>
          <Text size="xs" tone="muted" class={classes.status}>
            example/review · 2 files
          </Text>
        </If>
        <NativeButton class={classes.action} onPress={() => result.set("File undone")}>
          <Text size={phone ? "md" : "sm"}>{touch ? "Undo file" : "Discard"}</Text>
        </NativeButton>
        <NativeButton class={`${classes.action} ${classes.keep}`} onPress={() => result.set("All changes kept")}>
          <Text size={phone ? "md" : "sm"} tone="inherit">
            Keep all
          </Text>
        </NativeButton>
      </View>
      <If when={result()}>
        <Text size="xs" accessibilityLiveRegion="polite">
          {result()}
        </Text>
      </If>
    </View>
  );
}
