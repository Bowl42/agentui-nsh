// Source project-page fixtures, with native navigation, measured columns and caller-owned content.
import { signal, View } from "nsh";
import { type VirtualListActions, VirtualList, AgentAppPage, AgentAppProject, AgentAppProjectSection, AgentAppConversationList } from "agentui-nsh";
import { Button, Text, Input, Field, Label, FieldGroup, ScrollArea, DropdownMenuItem } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = {
  root: "flex-1 min-h-0",
  controls: "flex-row flex-wrap gap-2",
  body: "flex-1 min-h-0",
  form: "gap-4",
  row: "flex-row gap-4",
  label: "justify-center",
  list: "flex-1 min-h-0",
  snippet: "h-9",
  footer: "p-4 bg-muted",
  narrow: "w-80 flex-1",
  fields: "gap-6",
  fieldRow: "gap-4",
  fieldInput: "flex-1",
};
const modes = [
  "Settings",
  "Empty",
  "Untitled",
  "Back",
  "Footer",
  "Fill",
  "Compact",
  "Icons",
  "Facts",
  "Actions",
  "No path",
  "Wrap",
];
export function ProjectLayoutStories() {
  const mode = signal("Empty");
  const result = signal("No action");
  const fieldWidth = signal(752);
  let listActions: VirtualListActions | undefined;
  const rows = [
    { id: "one", title: "Review example", status: "running" as const, meta: ["linux-box", "main", "$0.12", "2h"] },
    { id: "two", title: "Check example", meta: ["acme", "feature", "$1.50", "1h"] },
    { id: "three", title: "Read example", meta: ["linux-box", null, "$0.03"] },
  ];
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Each of={modes}>
          {(m) => (
            <Button size="sm" onPress={() => mode.set(m())}>
              {m()}
            </Button>
          )}
        </Each>
      </View>
      <Text testID="layout-result">{result()}</Text>
      <View class={classes.body} testID="layout-body">
        <If when={mode() === "Settings"}>
          <AgentAppPage title="Settings">
            <View class={classes.fields} onLayout={(e) => fieldWidth.set(e.bounds.size.width)}>
              <FieldGroup>
                <Each
                  of={[
                    { label: "Device name", value: "linux-box" },
                    { label: "Port", value: "8080" },
                  ]}
                >
                  {(item) => (
                    <Field orientation={fieldWidth() >= 600 ? "horizontal" : "vertical"} class={classes.fieldRow}>
                      <View style={{ width: fieldWidth() >= 600 ? (fieldWidth() + 16) / 3 - 16 : undefined }}>
                        <Label htmlFor={`settings-${item().label}`}>{item().label}</Label>
                      </View>
                      <Input
                        id={`settings-${item().label}`}
                        testID={`settings:${item().label}`}
                        defaultValue={item().value}
                        class={fieldWidth() >= 600 ? classes.fieldInput : undefined}
                      />
                    </Field>
                  )}
                </Each>
              </FieldGroup>
            </View>
          </AgentAppPage>
        </If>
        <If when={mode() === "Empty"}>
          <AgentAppProject
            project={{ id: "app", path: "~/code/app" }}
            conversations={[]}
            onNewConversation={(id) => result.set(`Started ${id}`)}
          >
            <AgentAppProjectSection title="Earlier work">
              <Text>Check the example</Text>
            </AgentAppProjectSection>
          </AgentAppProject>
        </If>
        <If when={mode() === "No path"}>
          <AgentAppProject
            project={{ id: "acme", path: "", name: "acme" }}
            conversations={[]}
            onNewConversation={(id) => result.set(id)}
          />
        </If>
        <If when={mode() === "Back" || mode() === "Untitled"}>
          <AgentAppPage
            back={{ label: "Settings", href: "#settings", onClick: () => result.set("Back selected") }}
            title={mode() === "Back" ? "Security" : undefined}
            description={mode() === "Back" ? "Certificates for this device" : undefined}
          >
            <If when={mode() === "Untitled"} else={<Text>Certificate ready</Text>}>
              <View class={classes.form}>
                <Text role="header" size="lg">
                  sam
                </Text>
                <Input accessibilityLabel="Role" defaultValue="Viewer" />
              </View>
            </If>
          </AgentAppPage>
        </If>
        <If when={mode() === "Footer" || mode() === "Fill"}>
          <AgentAppPage
            testID="page-scroll"
            title="Snippets"
            fill={mode() === "Fill"}
            footer={
              <View testID="page-footer-content" class={classes.footer}>
                <Text>Export all</Text>
                <If when={mode() === "Fill"}>
                  <Button onPress={() => listActions?.scrollToIndex(1999)}>Last snippet</Button>
                </If>
              </View>
            }
          >
            <If
              when={mode() === "Fill"}
              else={
                <Each of={Array.from({ length: 50 }, (_, i) => i + 1)}>
                  {(i) => <Text class={classes.snippet}>Snippet {i()}</Text>}
                </Each>
              }
            >
              <VirtualList
                actionsRef={(a) => {
                  listActions = a;
                }}
                testID="snippet-list"
                items={Array.from({ length: 2000 }, (_, i) => i + 1)}
                getKey={(i) => String(i)}
                estimateSize={36}
                renderItem={(i) => <Text class={classes.snippet}>Snippet {i()}</Text>}
              />
            </If>
          </AgentAppPage>
        </If>
        <If when={["Compact", "Icons", "Facts", "Actions"].includes(mode())}>
          <AgentAppPage title="Conversations">
            <AgentAppConversationList
              conversations={rows.map((r) => ({
                ...r,
                icon: mode() === "Icons" ? ("BubbleChat" as const) : undefined,
                description: mode() === "Actions" ? "3 messages" : undefined,
              }))}
              metaAlign={["start", "start", "end", "end"]}
              density={mode() === "Compact" || mode() === "Icons" ? "compact" : "default"}
              href={(t) => ("conversation" in t ? `#/c/${t.conversation}` : undefined)}
              // agentui's `onSelect` routes a row's link (the TSX library's `onNavigate`).
              onSelect={(t) => result.set(`#/c/${t.conversation}`)}
              conversationActions={
                mode() === "Actions"
                  ? (row) => <Button onPress={() => result.set(`Pinned ${row.id}`)}>{`Pin ${row.id}`}</Button>
                  : undefined
              }
              conversationMenu={
                mode() === "Actions"
                  ? () => (
                      <>
                        <DropdownMenuItem>Rename</DropdownMenuItem>
                        <DropdownMenuItem>Delete</DropdownMenuItem>
                      </>
                    )
                  : () => <DropdownMenuItem>Rename</DropdownMenuItem>
              }
            />
            <If when={mode() === "Actions"}>
              <AgentAppProjectSection title="Instructions" description="What the agent reads first in this project.">
                <Text>Check the example before each change.</Text>
              </AgentAppProjectSection>
            </If>
          </AgentAppPage>
        </If>
        <If when={mode() === "Wrap"}>
          <View class={classes.narrow}>
            <AgentAppPage
              title="Snippets"
              description="Snippets saved from a conversation, to paste into another one, kept with the project in ~/code/app/.snippets/saved"
            >
              <Text>No snippets yet</Text>
            </AgentAppPage>
          </View>
        </If>
      </View>
    </View>
  );
}
export const page: Page = {
  id: "project-layout",
  title: "Project Layout",
  group: "components",
  fill: true,
  render: ProjectLayoutStories,
};
