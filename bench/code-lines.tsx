// Automatically streams into native TextView or opt-in TSX rows so native focus contention cannot lose input events.
import { cleanup, effect, mount, perfStats, setFpsEnabled, setFpsMode, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-3";
Promise.all([Storage.getItem("count"), Storage.getItem("renderer")]).then(([count, renderer]) => {
  const initial = Array.from({ length: Number(count ?? 500) }, (_, i) => `const item${i} = "acme sample ${i}";`).join(
    "\n",
  );
  mount(() => {
    const value = signal(initial),
      done = signal(false),
      report = signal(JSON.stringify({ chunks: 0, elapsedMs: 0, costs: [], samples: [] }));
    let timer: ReturnType<typeof setInterval> | undefined,
      chunks = 0;
    const costs: number[] = [],
      samples: unknown[] = [];
    setFpsEnabled(true);
    setFpsMode("hidden");
    effect(() => {
      const stats = perfStats();
      if (stats) samples.push(stats);
    });
    const begin = setTimeout(() => {
      const started = performance.now();
      timer = setInterval(() => {
        const before = performance.now();
        value.set(value() + `\nconst appended${chunks} = "sample";`);
        costs.push(performance.now() - before);
        chunks++;
        report.set(JSON.stringify({ chunks, elapsedMs: performance.now() - started, costs, samples }));
        if (chunks === 90) {
          clearInterval(timer);
          timer = undefined;
          report.set(JSON.stringify({ chunks, elapsedMs: performance.now() - started, costs, samples }));
          done.set(true);
        }
      }, 33);
    }, 500);
    cleanup(() => {
      clearTimeout(begin);
      if (timer) clearInterval(timer);
    });
    return (
      <Window id="code-bench" title="Code rendering benchmark">
        <View class={rootClass}>
          <Text>Code benchmark ready</Text>
          <If when={done()}>
            <Text>Stream complete</Text>
          </If>
          <Text accessibilityLabel={report()} testID="report">
            Report
          </Text>
          <CodeBlock
            value={value()}
            language="typescript"
            open
            lineNumbers
            wrap
            maxHeight={500}
            revealLine={renderer === "chunks" || renderer === "auto" ? value().split("\n").length - 1 : undefined}
            renderer={
              renderer === "auto" ? "auto" : renderer === "chunks" ? "chunks" : renderer === "rows" ? "lines" : "native"
            }
          />
        </View>
      </Window>
    );
  });
});
