// Controlled search, native keyword filtering and persistent create action.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerSelect } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const items = Array.from({ length: 26 }, (_, i) => ({
  value: `task-${i}`,
  label: i === 0 ? "main" : `feature/task-${i}`,
  description: i === 0 ? "~/code/app/main" : `~/code/app/task-${i}`,
  keywords: i === 12 ? ["candidate"] : [],
}));
mount(() => {
  const query = signal("");
  const chosen = signal("");
  return (
    <Window id="main" title="Picker search">
      <View class="p-4 gap-4">
        <ComposerSelect
          title="Checkout"
          testID="search"
          items={items}
          value="task-5"
          onValueChange={chosen.set}
          labels={{ search: "Find a worktree", empty: "No worktree" }}
        />
        <ComposerSelect
          title="Create checkout"
          testID="pinned"
          value="task-0"
          query={query()}
          onQueryChange={query.set}
          searchFrom={0}
          items={[
            { value: "new", label: query().trim() ? `New worktree ${query().trim()}` : "New worktree", pinned: true },
            ...(query().trim() ? items : items.slice(0, 3)),
          ]}
          onOpenChange={(open) => {
            if (!open) query.set("");
          }}
          onValueChange={chosen.set}
          labels={{ search: "Find a worktree", empty: "No worktree" }}
        />
        <Text>{`Chosen: ${chosen()}`}</Text>
      </View>
    </Window>
  );
});
