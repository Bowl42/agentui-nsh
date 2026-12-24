// An opened group's children arrive after it opened, as an app's file search does; items carry icons, groups and lines.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue, type ComposerSuggestion } from "agentui-nsh";
const choice = (id: string, label: string, more: Partial<ComposerSuggestion> = {}): ComposerSuggestion => ({
  type: "mention",
  trigger: "@",
  id,
  label,
  ...more,
});
const top = (files: ComposerSuggestion[]) => [
  choice("new", "New conversation", { icon: "Add01", group: "Start", description: "With another agent", opens: [] }),
  choice("files", "Files", { icon: "File01", group: "Browse", opens: files }),
  choice("conversations", "Conversations", { icon: "BubbleChat", group: "Browse", opens: [] }),
];
mount(() => {
  const value = signal<ComposerValue>([]),
    suggestions = signal(top([]));
  return (
    <Window id="main" title="Async choices">
      <View class="flex-1 bg-background p-4 gap-4 justify-end">
        <Composer
          rich
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          suggestions={suggestions()}
          onSuggestionPathChange={(path) => {
            if (path.at(-1) === "files") setTimeout(() => suggestions.set(top([choice("app", "app.ts", { icon: "File01" })])), 50);
          }}
          onSubmit={() => {}}
        />
      </View>
    </Window>
  );
});
