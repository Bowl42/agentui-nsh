// Composes native turn lifecycle and retained decisions with host-owned fold persistence.
import { mount, signal, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Button, Text, Icon } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const command = (id: string, status: "done" | "running" | "waiting" = "done"): AgentTurnPart => ({
  type: "tool",
  id,
  kind: "command",
  command: "acme check",
  status,
});
mount(() => {
  const shown = signal(true),
    folds = signal<Record<string, boolean>>({}),
    connection = signal<{ attempt: number; attempts: number } | "offline">({ attempt: 2, attempts: 5 });
  return (
    <Window id="states" title="Turn states">
      <Scroll class={rootClass}>
        <Button onPress={() => shown.set(!shown())}>Toggle messages</Button>
        <Button onPress={() => connection.set("offline")}>Go offline</Button>
        <If when={shown()}>
          <AgentTurn
            id="persist"
            status="done"
            defaultFolds={folds()}
            onFoldsChange={folds.set}
            parts={[
              command("persist-a"),
              command("persist-b"),
              { type: "content", id: "answer", content: <Text>Final answer</Text> },
            ]}
          />
        </If>
        <AgentTurn
          id="pending"
          status="running"
          startedAt={88000}
          metrics="38 tok/s"
          parts={[command("pending-command")]}
        />
        <AgentTurn
          id="reconnecting"
          status="running"
          connection={connection()}
          parts={[command("connected-command", "running")]}
        />
        <AgentTurn id="between" status="running" connection={connection()} parts={[command("between-command")]} />
        <AgentTurn id="waiting" status="running" parts={[command("waiting-command", "waiting")]} />
        <AgentTurn id="stopped" status="stopped" duration="2m 03s" parts={[command("stopped-command", "running")]} />
        <AgentTurn
          id="failed"
          status="error"
          duration="1m 40s"
          parts={[{ type: "tool", id: "failed-command", command: "acme check", status: "error", exitCode: 1 }]}
        />
        <AgentTurn
          id="decided"
          status="done"
          defaultFolds={{ "decided:work": true, "decision-command:run": true }}
          parts={[
            command("decision-command"),
            {
              type: "decision",
              id: "allowed",
              icon: <Icon name="SecurityCheck" />,
              title: "Allowed acme publish",
              meta: "Once · by you",
              details: <Text>acme publish --dry-run</Text>,
            },
            command("decision-command-two"),
            {
              type: "decision",
              id: "denied",
              icon: <Icon name="SecurityCheck" />,
              title: "Denied acme clean",
              meta: "By you",
            },
            { type: "content", id: "decision-answer", content: <Text>Kept the sample.</Text> },
          ]}
        />
      </Scroll>
    </Window>
  );
});
