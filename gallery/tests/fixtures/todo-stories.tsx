// Composes TodoList with five source states and translated count/status functions.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { TodoList, type TodoItem } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
const items: TodoItem[] = [
  { id: "one", title: "Inspect acme", status: "done" },
  { id: "two", title: "Read sample", status: "done" },
  { id: "three", title: "Update example", status: "running" },
  { id: "four", title: "Run checks", status: "pending" },
  { id: "five", title: "Review sample", status: "pending" },
];
mount(() => (
  <Window id="todo-stories" title="Todo stories">
    <View class={rootClass}>
      <TodoList testID="default" items={items} />
      <TodoList
        testID="labels"
        title="Tasks"
        items={items}
        labels={{
          done: (done, total) => `${done}/${total} finished`,
          status: { done: "Finished", running: "Working", pending: "Waiting" },
        }}
      />
    </View>
  </Window>
));
