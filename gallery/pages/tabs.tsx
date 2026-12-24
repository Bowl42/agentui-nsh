// Exercises the tabs wrapper with agentui-inspired variants and sample states.
// agentui's idiom: a tab list is named by aria-label (accessibilityLabel), a tab's icon is a child.
import { Icon, Tabs, TabsList, TabsTrigger, TabsContent, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "tabs",
  title: "Tabs",
  group: "ui",
  render: () => (
    <>
      {(["default", "line"] as const).map((variant) => (
        <Section title={variant}>
          <Tabs defaultValue="overview">
            <TabsList variant={variant} rule={variant === "line"} accessibilityLabel={`${variant} sections`}>
              <TabsTrigger value="overview">Overview</TabsTrigger>
              <TabsTrigger value="files">Files</TabsTrigger>
              <TabsTrigger value="disabled" disabled>
                Unavailable
              </TabsTrigger>
            </TabsList>
            <TabsContent value="overview">
              <Text>Overview content</Text>
            </TabsContent>
            <TabsContent value="files">
              <Text>Files content</Text>
            </TabsContent>
          </Tabs>
        </Section>
      ))}
      <Section title="Icons and labels">
        <Tabs defaultValue="preview">
          <TabsList accessibilityLabel="Preview mode">
            <TabsTrigger value="preview">
              <Icon name="Browser" />
              Preview
            </TabsTrigger>
            <TabsTrigger value="code">
              <Icon name="Code" />
              Code
            </TabsTrigger>
          </TabsList>
        </Tabs>
      </Section>
      <Section title="Vertical">
        <Tabs orientation="vertical" defaultValue="general">
          <TabsList accessibilityLabel="Settings">
            <TabsTrigger value="general">General</TabsTrigger>
            <TabsTrigger value="advanced">Advanced</TabsTrigger>
          </TabsList>
          <TabsContent value="general">
            <Text>General settings</Text>
          </TabsContent>
          <TabsContent value="advanced">
            <Text>Advanced settings</Text>
          </TabsContent>
        </Tabs>
      </Section>
    </>
  ),
};
