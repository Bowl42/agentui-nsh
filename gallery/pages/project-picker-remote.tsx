// Caller-owned asynchronous project results exercise native picker pagination and retained names.
import { signal, View } from "nsh";
import { ProjectPicker } from "agentui-nsh";
import type { AppProject } from "agentui/native";
import { Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { root: "p-4 gap-4", field: "w-72" };
const projects = Array.from({ length: 47 }, (_, i) => ({ id: `project-${i + 1}`, path: `~/code/project-${i + 1}` }));
/** Remote story: simulated responses deliberately include a result outside the literal query. */
export function ProjectPickerRemoteStory() {
  const value = signal<string | null>(null);
  const rows = signal<AppProject[]>(projects.slice(0, 20));
  const query = signal("");
  const loading = signal(false);
  const calls = signal(0);
  const result = signal("Ready");
  let requestVersion = 0;
  const matches = () => (query() === "project-4" ? [...projects.slice(41), projects[11]] : query() ? [] : projects);
  const request = (count: number) => {
    const version = ++requestVersion;
    const next = matches().slice(0, count);
    loading.set(true);
    // Simulate an asynchronous response without making correctness depend on a wall-clock timer.
    Promise.resolve().then(() => {
      if (version !== requestVersion) return;
      rows.set(next);
      loading.set(false);
    });
  };
  return (
    <View class={classes.root}>
      <View class={classes.field}>
        <ProjectPicker
          testID="remote-project"
          variant="outline"
          projects={rows()}
          value={value()}
          onValueChange={value.set}
          loading={loading()}
          onQueryChange={(next) => {
            query.set(next);
            request(20);
          }}
          onLoadMore={
            rows().length < matches().length
              ? () => {
                  calls.set(calls() + 1);
                  request(rows().length + 20);
                }
              : undefined
          }
          onAddProject={(_, q) => result.set(`Add:${q}`)}
        />
      </View>
      <Text testID="remote-count">Rows: {rows().length}</Text>
      <Text testID="remote-state">{loading() ? "Request pending" : "Request settled"}</Text>
      <Text testID="remote-calls">Loads: {calls()}</Text>
      <Text>{result()}</Text>
    </View>
  );
}
export const page: Page = {
  id: "project-picker-remote",
  title: "Remote Project Picker",
  group: "components",
  render: ProjectPickerRemoteStory,
};
