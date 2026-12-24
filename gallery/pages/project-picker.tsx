// Project picker stories use fictional local, unavailable, remote and retained project values.
import { signal, View } from "nsh";
import { Text, Button, Field, FieldLabel, FieldDescription, Icon } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
import { ProjectPicker } from "agentui-nsh";
const classes = { field: "w-72" };
const groups = [
  {
    id: "local",
    label: "Local",
    projects: [
      { id: "app", path: "~/code/app" },
      { id: "docs", path: "~/code/docs" },
    ],
  },
  { id: "remote", label: "linux-box", unavailable: "Offline", projects: [{ id: "other", path: "~/work/app" }] },
];
export function ProjectPickerUpgradeStories() {
  const open = signal(false);
  const value = signal<string | null>(null);
  const projects = [
    { id: "app", path: "~/code/app", detail: "main · 2h" },
    { id: "docs", path: "~/code/docs", detail: "A long project detail that must stay within its row" },
    // The app's own detail, as a web app's: a branch beside its icon, then when it was last used.
    {
      id: "site",
      path: "~/code/acme/packages/web/apps/marketing/site",
      detailLabel: "fix/header · 5m",
      detail: () => (
        <View class="flex-row items-center gap-3">
          <View class="flex-row items-center gap-1 min-w-0 shrink">
            <Icon name="GitBranch" size="xs" tone="muted" />
            <Text size="xs" tone="muted" class="min-w-0 shrink line-clamp-1">
              fix/header
            </Text>
          </View>
          <Text size="xs" tone="muted" class="shrink-0">
            5m
          </Text>
        </View>
      ),
    },
  ];
  return (
    <>
      <Button onPress={() => open.set(true)}>Open from the app</Button>
      <Text>{open() ? "Picker open" : "Picker closed"}</Text>
      <ProjectPicker
        testID="controlled-project"
        projects={projects}
        value={value()}
        onValueChange={value.set}
        open={open()}
        onOpenChange={open.set}
      />
      <ProjectPicker
        testID="no-none-project"
        projects={projects}
        none={false}
        value={value()}
        onValueChange={value.set}
        labels={{ none: "Choose a project" }}
      />
      <ProjectPicker testID="no-none-groups" groups={groups} none={false} value={value()} onValueChange={value.set} />
    </>
  );
}
function Demo() {
  const value = signal<string | null>("app");
  const group = signal<string | undefined>(undefined);
  const result = signal("Ready");
  return (
    <>
      <Section title="App-controlled and required">
        <ProjectPickerUpgradeStories />
      </Section>
      <Section title="Field">
        <Field class={classes.field}>
          <FieldLabel>Project</FieldLabel>
          <ProjectPicker
            testID="project-field"
            accessibilityLabel="Project"
            variant="outline"
            projects={groups[0].projects}
            value={value()}
            onValueChange={value.set}
          />
          <FieldDescription>Where the conversation runs.</FieldDescription>
        </Field>
      </Section>
      <Section title="Groups">
        <ProjectPicker
          testID="projects"
          variant="outline"
          groups={groups}
          value={value()}
          group={group()}
          onValueChange={(id, g) => {
            value.set(id);
            group.set(g);
            result.set(`${id ?? "none"}:${g}`);
          }}
          onAddProject={(g, q) => result.set(`Add:${g}:${q}`)}
          footer={
            <Button variant="ghost" onPress={() => result.set("Browse requested")}>
              Browse folders…
            </Button>
          }
        />
        <Text>{result()}</Text>
      </Section>
      <Section title="One group">
        <ProjectPicker
          testID="one-project-group"
          groups={groups.slice(0, 1)}
          value={value()}
          onValueChange={value.set}
          onAddProject={() => result.set("Add one")}
        />
      </Section>
      <Section title="Selected outside results">
        <ProjectPicker
          testID="retained-project"
          projects={[]}
          value="far"
          selected={{ id: "far", path: "~/code/far-away" }}
          onValueChange={() => {}}
        />
      </Section>
    </>
  );
}
export const page: Page = { id: "project-picker", title: "Project Picker", group: "components", render: Demo };
