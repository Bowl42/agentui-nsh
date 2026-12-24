import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer, LongRun, LongText, UsageSummary, PdfViewer, TerminalViewer, UsageSummaryRows } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";

mount(() => {
  const session = { id: "one", title: "app", output: "ready", status: <Text testID="rich-status">Ready</Text> };
  const cleared = signal(false);
  return (
  <Window id="main" title="Viewer labels">
    <View class="flex-1">
      <LongRun text={"a".repeat(1100)} labels={{ longRunMore: (count: number) => `Reveal ${count}` }} />
      <LongText labels={{ longRunMore: (count: number) => `Expand ${count}` }}>{"b".repeat(1200)}</LongText>
      <UsageSummary defaultOpen totals={[{ value: "2", unit: "calls" }]} labels={{ about: (name) => `Inspect ${name}` }}>
        <UsageSummaryRows rows={[{ label: "Runs", unit: "calls", value: "2", source: "Example" }]} />
      </UsageSummary>
      <UsageSummaryRows
        rows={[{ label: "Calls", unit: "calls", value: "2", source: "Example" }]}
        labels={{ about: (label) => `Explain ${label}` }}
      />
      <View class="h-48">
        <FilesViewer name="acme" files={[{ id: "one", name: "one" }]} labels={{ items: (count: number) => `Entries ${count}` }} />
      </View>
      <View class="h-48">
        <PdfViewer name="notes.pdf" pages={[{ width: 200, height: 300, text: "Example" }]}
          labels={{ page: (page: number, total: number) => `Sheet ${page} of ${total}` }} />
      </View>
      <View class="h-48">
        <TerminalViewer sessions={[session]} onClear={(value) => cleared.set(value === session)} />
      </View>
      <Text>{cleared() ? "Original session" : "Waiting"}</Text>
    </View>
  </Window>
  );
});
