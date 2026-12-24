// Source split stories adapted to native point sizes and automatic handles.
import { ResizablePanelGroup, ResizablePanel, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = {
  group: "h-50 w-full border border-border rounded-(--radius-lg)",
  pane: "items-center justify-center",
};
export const page: Page = {
  id: "resizable",
  title: "Resizable",
  group: "ui",
  render: () => (
    <>
      <Section title="Default">
        <ResizablePanelGroup class={classes.group} handleAccessibilityLabel="Resize chats">
          <ResizablePanel testID="chats-pane" class={classes.pane}>
            <Text>Chats</Text>
          </ResizablePanel>
          <ResizablePanel class={classes.pane}>
            <Text>Transcript</Text>
          </ResizablePanel>
        </ResizablePanelGroup>
      </Section>
      <Section title="Vertical">
        <ResizablePanelGroup orientation="vertical" class={classes.group} handleAccessibilityLabel="Resize header">
          <ResizablePanel minSize={32} defaultSize={50} testID="header-pane" class={classes.pane}>
            <Text>Header</Text>
          </ResizablePanel>
          <ResizablePanel minSize={32} class={classes.pane}>
            <Text>Content</Text>
          </ResizablePanel>
        </ResizablePanelGroup>
      </Section>
      <Section title="With handle">
        <ResizablePanelGroup withHandle class={classes.group} handleAccessibilityLabel="Resize sidebar">
          <ResizablePanel defaultSize={200} testID="sidebar-pane" class={classes.pane}>
            <Text>Sidebar</Text>
          </ResizablePanel>
          <ResizablePanel class={classes.pane}>
            <Text>Details</Text>
          </ResizablePanel>
        </ResizablePanelGroup>
      </Section>
    </>
  ),
};
