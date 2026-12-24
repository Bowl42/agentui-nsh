// Native fixture measures keyed answers and six-column retained media without gallery navigation.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Button, Text, MessageScroller } from "agentui-nsh/ui";
const classes = {
  root: "p-4 gap-3 bg-background flex-1",
  image: "h-12 bg-muted rounded-(--radius-md)",
  row: "h-12 bg-muted",
  viewport: "h-48",
  history: "h-96",
};
mount(() => {
  const done = signal(false);
  let mounts = 0;
  function Answer() {
    mounts++;
    return <Text testID="stable-answer">Checks passed.</Text>;
  }
  const content = <Answer />;
  const media: AgentTurnPart[] = Array.from({ length: 7 }, (_, i) => ({
    type: "tool",
    id: `media-${i}`,
    status: "done",
    mediaLayout: "image",
    media: (
      <View testID={`image-${i}`} class={classes.image}>
        <Text>{`Image ${i + 1}`}</Text>
      </View>
    ),
  }));
  media.push({
    type: "tool",
    id: "video",
    status: "done",
    mediaLayout: "row",
    media: (
      <View testID="video" class={classes.row}>
        <Text>Video collection</Text>
      </View>
    ),
  });
  return (
    <Window id="main" title="Turn fixture" defaultSize={{ width: 720, height: 800 }}>
      <View class={classes.root}>
        <Button onPress={() => done.set(true)}>Complete turn</Button>
        <Text>{`${done() ? "Done" : "Running"}: ${mounts} answer mount`}</Text>
        <View class={classes.viewport}>
          <MessageScroller
            each={["history", "turn"]}
            keyExtractor={(item) => item}
            testID="fixture-scroller"
            estimatedItemSize={180}
          >
            {(item) => (
              <If
                when={item() === "turn"}
                else={
                  <View class={classes.history}>
                    <Text>Earlier context</Text>
                  </View>
                }
              >
                <AgentTurn
                  id="fixture-turn"
                  status={done() ? "done" : "running"}
                  parts={[
                    {
                      type: "tool",
                      id: "fixture-read",
                      kind: "read",
                      path: "src/app.ts",
                      status: "done",
                      details: () => <Text>Read the application entry.</Text>,
                    },
                    { type: "content", id: "fixture-answer", content },
                  ]}
                />
              </If>
            )}
          </MessageScroller>
        </View>
        <AgentTurn id="media-turn" status="done" parts={media} defaultFolds={{ "media-turn:work": false }} />
      </View>
    </Window>
  );
});
