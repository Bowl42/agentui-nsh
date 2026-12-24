// Exercises automatic folds, native search reveal and host-owned scroll anchoring.
import { mount, signal, Scroll, View, type ScrollRef, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnHandle, type AgentTurnPart } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = {
  root: "p-4 gap-2 bg-background flex-1",
  viewport: "h-80",
  context: "h-24",
  tail: "h-96",
  row: "flex-row gap-2",
};
mount(() => {
  const status = signal<"running" | "done">("running");
  const selected = signal("");
  const captures = signal(0);
  let turn: AgentTurnHandle | undefined;
  let scroll: ScrollRef | undefined;
  let answer: ViewRef | undefined;
  let offset = 0;
  let anchor: number | undefined;
  const parts: AgentTurnPart[] = [
    { type: "tool", id: "read-one", status: "done", kind: "read", path: "src/app.ts" },
    { type: "tool", id: "read-again", status: "done", kind: "read", path: "src/app.ts" },
    { type: "tool", id: "edit-one", status: "done", kind: "edit", path: "src/app.ts" },
    { type: "tool", id: "command-one", status: "done", kind: "command", command: "node check.js" },
    { type: "tool", id: "custom-one", status: "done", kind: "agent" },
    { type: "tool", id: "custom-two", status: "done", kind: "agent" },
    { type: "tool", id: "other-one", status: "done" },
    ...Array.from({ length: 6 }, (_, index): AgentTurnPart[] => [
      {
        type: "content",
        id: `note-${index}`,
        content: (
          <View class={classes.context}>
            <Text>{`Context ${index + 1}`}</Text>
          </View>
        ),
      },
      { type: "tool", id: `step-${index}`, status: "done", kind: "read", path: `src/step-${index}.ts` },
    ]).flat(),
    {
      type: "superseded",
      id: "attempt",
      parts: [
        { type: "tool", id: "old-read", status: "done", kind: "read", path: "src/old.ts" },
        { type: "tool", id: "old-run", status: "done", kind: "command", command: "node old.js" },
      ],
    },
    {
      type: "content",
      id: "fold-answer",
      content: (
        <View ref={(node) => (answer = node)} testID="fold-answer-text">
          <Text>Finished answer.</Text>
        </View>
      ),
    },
  ];
  return (
    <Window id="main" title="Turn folds" defaultSize={{ width: 720, height: 800 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          <Button onPress={() => status.set("done")}>Finish untouched</Button>
          <Button onPress={() => answer?.reveal({ vertical: "start", animated: false })}>Read answer</Button>
          <Button
            onPress={() => {
              turn?.revealPart("read-again");
              selected.set("read-again");
            }}
          >
            Find read
          </Button>
          <Button
            onPress={() => {
              turn?.revealPart("old-run");
              selected.set("old-run");
            }}
          >
            Find attempt
          </Button>
        </View>
        <Text>{selected()}</Text>
        <Text>{`Anchor captures: ${captures()}`}</Text>
        <Scroll
          class={classes.viewport}
          testID="fold-scroll"
          ref={(node) => (scroll = node)}
          onScroll={(event) => (offset = event.offset.y)}
        >
          <AgentTurn
            id="fold-turn"
            status={status()}
            parts={parts}
            ref={(handle) => (turn = handle)}
            kinds={{ agent: (count) => `explored with ${count} agents` }}
            onBeforeFold={async () => {
              captures.set(captures() + 1);
              anchor = (await answer?.measure())?.pagePosition.y;
            }}
            onAfterFold={async () => {
              const after = (await answer?.measure())?.pagePosition.y;
              if (anchor !== undefined && after !== undefined)
                scroll?.scrollTo({ y: offset + after - anchor, animated: false });
            }}
          />
          <View class={classes.tail}>
            <Text>Later context.</Text>
          </View>
        </Scroll>
        <AgentTurn
          id="no-answer"
          status="done"
          parts={[{ type: "tool", id: "no-answer-read", status: "done", kind: "read", path: "src/app.ts" }]}
        />
      </View>
    </Window>
  );
});
