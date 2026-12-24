// Exercises native MessageScroller recycling with mixed agentui conversation content.
import { cleanup, effect, Image, mount, perfStats, setFpsEnabled, setFpsMode, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, CodeBlock, MessageScroller, Text, type MessageScrollerHandle } from "agentui-nsh/ui";
import { AgentTurn, Markdown, type AgentTurnPart } from "agentui-nsh";

const metricsClass = "h-4 max-h-4 shrink-0 overflow-hidden";
const rootClass = "flex-1 bg-background";
const toolsClass = "flex-row gap-2 p-2";
const rowClass = "gap-2 p-3";
const imageClass = "w-48 h-32";
const prose = "Acme checks the sample and reports the result. Sam can inspect each step before continuing.\n\n";
const code = Array.from({ length: 32 }, (_, i) => `const sample${i} = ${i};`).join("\n");
const imageSource =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/l9sAAAAASUVORK5CYII=";
let count = 200;
let immutable = false;
let agentTurns = false;
let estimate = 120;
let longReply = false;
// Keep the content element and part references stable; its text has its own binding.
function ToolTurn(props: { id: string; text: string }) {
  const answer = <Markdown streaming>{props.text}</Markdown>;
  const parts: AgentTurnPart[] = [
    ...Array.from({ length: 12 }, (_, i): AgentTurnPart => ({
      type: "tool",
      id: `step-${i}`,
      kind: "read",
      path: "src/sample.ts",
      status: "done",
    })),
    { type: "content", id: "answer", content: answer },
  ];
  return <AgentTurn id={props.id} status="running" parts={parts} />;
}
const rows = (start: number, length: number) =>
  Array.from({ length }, (_, i) => ({
    id: `sample-${start + i}`,
    kind: (((start + i) % 5) + 5) % 5,
    body: prose.repeat(3),
  }));
function App() {
  const initial = rows(0, count);
  if (longReply) initial[initial.length - 1].body = prose.repeat(200);
  const messages = signal(initial);
  const suffix = signal("");
  const stats = signal("{}");
  let handle: MessageScrollerHandle;
  let timer: ReturnType<typeof setInterval> | undefined;
  let live = 0;
  let mounts = 0;
  let evaluations = 0;
  let chunks = 0;
  const costs: number[] = [];
  const samples: unknown[] = [];
  const opened = performance.now();
  let firstEndMs: number | null = null;
  setFpsEnabled(true);
  setFpsMode("hidden");
  effect(() => {
    const sample = perfStats();
    if (sample) samples.push(sample);
  });
  cleanup(() => {
    if (timer) clearInterval(timer);
  });
  const report = () =>
    stats.set(JSON.stringify({ count, live, mounts, evaluations, chunks, costs, samples, firstEndMs }));
  return (
    <View class={rootClass}>
      <View class={toolsClass}>
        <Button
          onPress={() => {
            chunks = 0;
            costs.length = 0;
            samples.length = 0;
            timer = setInterval(() => {
              const start = performance.now();
              if (immutable) {
                const current = messages();
                messages.set([
                  ...current.slice(0, -1),
                  { ...current[current.length - 1], body: current[current.length - 1].body + " Sample chunk." },
                ]);
              } else suffix.set(suffix() + " Sample chunk.");
              costs.push(performance.now() - start);
              chunks++;
              if (chunks === 90) {
                clearInterval(timer);
                timer = undefined;
                report();
              }
            }, 1000 / 30);
          }}
        >
          Stream
        </Button>
        <Button onPress={() => messages.set([...rows(-100, 100), ...messages()])}>Prepend</Button>
        <Button onPress={() => handle.scrollToEnd()}>End</Button>
        <Button onPress={report}>Report</Button>
      </View>
      <Text testID="metrics" size="xs" class={metricsClass}>
        {stats()}
      </Text>
      <MessageScroller
        each={messages()}
        estimatedItemSize={estimate}
        keyExtractor={(m) => m.id}
        testID="viewport"
        ref={(h) => {
          handle = h;
        }}
        onPositionChange={(s) => {
          if (s.atEnd && s.contentHeight > 0 && firstEndMs === null) firstEndMs = performance.now() - opened;
        }}
      >
        {(item) => {
          live++;
          mounts++;
          cleanup(() => {
            live--;
          });
          const body = () => {
            evaluations++;
            return item().body + (item().id === `sample-${count - 1}` ? suffix() : "");
          };
          return (
            <View class={rowClass} testID={item().id}>
              <Text size="xs">{item().id}</Text>
              <If when={item().kind === 0}>
                <Text>Sam: inspect the acme sample.</Text>
              </If>
              <If when={item().kind === 1}>
                <Markdown streaming={item().id === `sample-${count - 1}`}>{body()}</Markdown>
              </If>
              <If when={item().kind === 2}>
                <CodeBlock value={code} open={false} lines={4} />
              </If>
              <If when={item().kind === 3}>
                <CodeBlock value={code} open lines={4} />
              </If>
              <If when={item().kind === 4}>
                <If when={!agentTurns}>
                  <Text>Tool: read sample — complete</Text>
                </If>
                <Image src={imageSource} class={imageClass} />
                <If when={!agentTurns}>
                  <Markdown streaming>{body()}</Markdown>
                </If>
                <If when={agentTurns}>
                  <ToolTurn id={item().id} text={body()} />
                </If>
              </If>
            </View>
          );
        }}
      </MessageScroller>
    </View>
  );
}
Promise.all([
  Storage.getItem("count"),
  Storage.getItem("immutable"),
  Storage.getItem("agentTurns"),
  Storage.getItem("estimate"),
  Storage.getItem("longReply"),
]).then(([value, mode, agent, size, long]) => {
  count = Number(value ?? "200");
  immutable = mode === "true";
  agentTurns = agent === "true";
  estimate = Number(size ?? "120");
  longReply = long === "true";
  mount(() => (
    <Window id="main" title="Conversation performance">
      <App />
    </Window>
  ));
});
