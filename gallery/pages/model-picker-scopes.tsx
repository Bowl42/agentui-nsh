// Source scope/place fixture with controlled callbacks and made-up model/account data.
import { signal, View } from "nsh";
import { type Page } from "../page";
import { ModelPicker, UsageMeterList, type ModelGroup } from "agentui-nsh";
import { Icon, Text } from "agentui-nsh/ui";
const efforts = [
  { value: "low", label: "Low" },
  { value: "medium", label: "Medium" },
  { value: "high", label: "High" },
];
export function ScopedModels(props: { longGroup?: boolean } = {}) {
  const groups: ModelGroup[] = [
    {
      id: "pro",
      label: "Pro plan",
      section: "Subscriptions",
      scope: "agent",
      place: "cloud",
      labelEnd: "94%",
      subtitle: "Signed in as sam@example.com",
      header: (
        <UsageMeterList
          variant="compact"
          meters={[
            { label: "5 hours", value: 94, valueText: "94%", detail: "Resets in 2h", tone: "warning" },
            { label: "Week", value: 40, valueText: "40%", detail: "Resets Monday" },
          ]}
        />
      ),
      models: [
        { id: "opus", label: "Opus", efforts, defaultEffort: "medium" },
        { id: "sonnet", label: "Sonnet", efforts },
        ...(props.longGroup ? Array.from({ length: 24 }, (_, i) => ({ id: `extra-${i}`, label: `Extra ${i}` })) : []),
      ],
    },
    {
      id: "team",
      label: "Team plan",
      section: "Subscriptions",
      scope: "agent",
      place: "cloud",
      models: [{ id: "team-sonnet", label: "Team Sonnet", efforts }],
    },
    {
      id: "key",
      label: "Acme key",
      section: "API keys",
      scope: "agent",
      place: "cloud",
      models: [{ id: "gpt", label: "gpt" }],
    },
    {
      id: "local",
      label: "Ollama",
      section: "Local",
      scope: "agent",
      place: "linux-box",
      models: [
        { id: "glm", label: "glm" },
        { id: "qwen", label: "qwen" },
      ],
    },
    {
      id: "review",
      label: "Pro plan",
      section: "Subscriptions",
      scope: "reviewer",
      place: "cloud",
      models: [{ id: "haiku", label: "Haiku" }],
    },
  ];

  const model = signal<string | null>("opus"),
    effort = signal<string | null>("high"),
    scope = signal("agent"),
    place = signal("cloud"),
    sections = signal<Record<string, boolean>>({}),
    events = signal<string[]>([]);
  const log = (text: string) => events.set([...events(), text]);
  return (
    <View class="p-4 gap-4">
      <ModelPicker
        testID="picker"
        groups={groups}
        value={model()}
        onValueChange={(v) => {
          model.set(v);
          log("model:" + v);
        }}
        effort={effort()}
        onEffortChange={(v) => {
          effort.set(v);
          log("effort:" + v);
        }}
        scopesSubtitle={`Installed on ${place()}`}
        scopes={[
          { id: "agent", label: "Agent", icon: <Icon name="Robot01" /> },
          { id: "reviewer", label: "Reviewer", icon: <Icon name="Search01" /> },
          { id: "writer", label: "Writer", icon: <Icon name="PencilEdit01" /> },
        ]}
        scope={scope()}
        onScopeChange={(v) => {
          scope.set(v);
          log("scope:" + v);
        }}
        places={[
          { id: "cloud", label: "Cloud" },
          { id: "linux-box", label: "linux-box", dot: true },
          { id: "laptop", label: "Laptop", loading: true },
        ]}
        place={place()}
        onPlaceChange={(v) => {
          place.set(v);
          log("place:" + v);
        }}
        sectionOpen={sections()}
        onSectionOpenChange={(s, v) => {
          sections.set({ ...sections(), [s]: v });
          log(s + ":" + v);
        }}
        triggerLead={{
          icon: <Icon name="Robot01" />,
          label: scope() === "agent" ? "Agent" : scope() === "reviewer" ? "Reviewer" : "Writer",
        }}
        searchFrom={0}
        customInput
        onCustomModel={(id, at) => log("custom:" + id + ":" + at.group)}
      />
      <Text testID="events">{events().join("|")}</Text>
    </View>
  );
}
export const page: Page = {
  id: "model-picker-scopes",
  title: "Model Scopes",
  group: "components",
  render: ScopedModels,
};
