// Nested caller choices preserve the native suggestion trigger while navigating their tree.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue, type ComposerSuggestion } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const choice = (id: string, label: string, opens?: ComposerSuggestion[]): ComposerSuggestion => ({
  type: "mention",
  trigger: "@",
  id,
  label,
  opens,
});
const suggestions = [
  choice("new", "New conversation", [choice("reviewer", "Reviewer"), choice("planner", "Planner")]),
  choice("conversations", "Conversations", [choice("release", "Release notes"), choice("flaky", "Flaky test")]),
  choice("files", "Files", [choice("app", "app.ts"), choice("readme", "README.md")]),
];
mount(() => {
  const value = signal<ComposerValue>([]),
    path = signal("");
  return (
    <Window id="main" title="Nested choices">
      <View class="flex-1 bg-background p-4 gap-4 justify-end">
        <Composer
          rich
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          suggestions={suggestions}
          onSuggestionPathChange={(v) => path.set(v.join("/"))}
          onSubmit={() => {}}
        />
        <Text>{`Path: ${path()}`}</Text>
        <Text>{JSON.stringify(value())}</Text>
      </View>
    </Window>
  );
});
