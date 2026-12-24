// Source plan embedding and six passive error states use native composition.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { TodoList, MessageError, type MessageErrorStatus } from "agentui-nsh";
import { Popover, Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-2";
const statuses: MessageErrorStatus[] = ["waiting", "retrying", "exhausted", "failed", "cancelled", "unknown"];
mount(() => {
  const retries = signal(0);
  return (
    <Window id="main" title="Status compositions">
      <View class={rootClass}>
        <Popover testID="plan-popup" title="Plan" class="w-80 p-0" trigger={<Button>Plan</Button>}>
          {() => (
            <TodoList
              embedded
              testID="plan"
              items={[
                { id: "one", title: "Inspect acme", status: "done" },
                { id: "two", title: "Run checks", status: "running" },
              ]}
            />
          )}
        </Popover>
        {statuses.map((status) => (
          <MessageError
            testID={`error:${status}`}
            status={status}
            title={status === "cancelled" ? "Stopped before an answer" : "Example request"}
            description={status === "exhausted" ? "Try again later, or pick another model." : undefined}
            retry={
              status === "waiting"
                ? { at: Date.now() + 30000, attempt: 2, attempts: 5 }
                : status === "retrying"
                  ? { attempt: 3, attempts: 5 }
                  : { attempts: 5 }
            }
            action={
              status === "unknown" ? <Button onPress={() => retries.set(retries() + 1)}>Send again</Button> : undefined
            }
          />
        ))}
        <Text>{`Retries ${retries()}`}</Text>
      </View>
    </Window>
  );
});
