// Shows all plan statuses, reactive counts, custom labels and the explicit embedded surface.
import { signal } from "nsh";
import { TodoList, type TodoItem } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
function Examples() {
  const items = signal<TodoItem[]>([
    { id: "one", title: "Read the example", status: "done" },
    { id: "two", title: "Update the example", status: "running" },
    { id: "three", title: "Run the checks", status: "pending" },
  ]);
  return (
    <>
      <Section title="Plan">
        <TodoList items={items()} />
        <Button testID="todo:complete" onPress={() => items.set(items().map((item) => ({ ...item, status: "done" })))}>
          Complete all
        </Button>
      </Section>
      <Section title="Custom labels">
        <TodoList
          title="Checklist"
          items={items()}
          labels={{
            done: (done, total) => `${done}/${total} complete`,
            status: { pending: "Pending", running: "Working", done: "Complete" },
          }}
        />
      </Section>
      <Section title="Empty">
        <TodoList title="Empty plan" items={[]} />
      </Section>
      <Section title="Embedded">
        <TodoList embedded items={items()} />
      </Section>
    </>
  );
}
export const page: Page = { id: "todo-list", title: "Todo list", group: "components", render: () => <Examples /> };
