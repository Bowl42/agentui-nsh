// Exercises the native diagram adapter with a deterministic SVG renderer, refusal, and a streamed fence.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const flow = "flowchart LR\n  A[Push] --> B";
mount(() => {
  const mode = signal("valid");
  const running = signal(true);
  const calls = signal(0);
  const palette = signal("");
  let finish: (() => void) | undefined;
  const render = async (code: string, theme: { foreground: string; background: string; border: string }) => {
    calls.set(calls() + 1);
    palette.set(JSON.stringify(theme));
    if (code.includes("Slow"))
      await new Promise<void>((resolve) => {
        finish = resolve;
      });
    if (code.includes("((")) throw new Error("Invalid sample diagram");
    return {
      width: 320,
      height: 100,
      svg: `<svg xmlns="http://www.w3.org/2000/svg" width="320" height="100" viewBox="0 0 320 100"><rect x="8" y="24" width="100" height="48" fill="${theme.background}" stroke="${theme.border}"/><path d="M108 48H208" stroke="${theme.foreground}"/><rect x="208" y="24" width="100" height="48" fill="${theme.background}" stroke="${theme.border}"/></svg>`,
    };
  };
  return (
    <Window id="diagram" title="Markdown diagrams">
      <View class={rootClass}>
        <Button onPress={() => mode.set("invalid")}>Invalid diagram</Button>
        <Button onPress={() => mode.set("slow")}>Slow diagram</Button>
        <Button onPress={() => finish?.()}>Resolve diagram</Button>
        <Button
          onPress={() => {
            running.set(true);
            mode.set("stream");
          }}
        >
          Stream diagram
        </Button>
        <Button onPress={() => running.set(false)}>Finish diagram</Button>
        <Text>{`Calls: ${calls()}`}</Text>
        <Text tone="muted">Muted reference</Text>
        <Text>{`Palette: ${palette()}`}</Text>
        <Markdown renderDiagram={render} streaming={mode() === "stream"} isAnimating={running()}>
          {"```mermaid\n" +
            (mode() === "invalid"
              ? "flowchart LR\n A -->\n (("
              : mode() === "slow"
                ? "flowchart LR\n A[Slow] --> B"
                : flow) +
            (mode() === "stream" && running() ? "" : "\n```")}
        </Markdown>
      </View>
    </Window>
  );
});
