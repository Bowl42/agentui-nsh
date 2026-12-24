// Grouped recent files preserve heading boundaries in list, grid and column presentations.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer } from "agentui-nsh";
const root = "flex-1";
const selected = signal<string | null>(null);
mount(() => (
  <Window id="main" title="Grouped files">
    <View class={root}>
      {/* As agentui's Groups story: the app keeps the pick (agentui's `selected` and
          `onSelect` are required) and its order in each group (`defaultSort: null`; agentui
          sorts a group's files by name otherwise). */}
      <FilesViewer
        name="Recent"
        defaultSort={null}
        selected={selected()}
        onSelect={(file) => selected.set(file.id)}
        groups={[
          {
            key: "today",
            label: "Today",
            files: [
              { id: "notes", name: "notes.md" },
              { id: "hero", name: "hero.png" },
              { id: "drafts", name: "drafts", directory: true, children: [] },
            ],
          },
          {
            key: "earlier",
            label: "Earlier",
            files: [
              { id: "plans", name: "plan.csv" },
              { id: "readme", name: "readme.md" },
            ],
          },
        ]}
      />
    </View>
  </Window>
));
