// Terminal receives appended caller bytes and an ANSI palette without running a process.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { TerminalViewer } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const classes = { root: "flex-1", controls: "flex-row" };
mount(() => {
  const lines = signal(80),
    colors = signal(false);
  return (
    <Window id="main" title="Terminal live">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button onPress={() => lines.set(lines() + 20)}>Append</Button>
          <Button onPress={() => colors.set(true)}>Palette</Button>
        </View>
        <TerminalViewer
          sessions={[
            {
              id: "log",
              title: "Output",
              output: colors()
                ? "\x1b[31mred\x1b[0m\n\x1b[2;31mdim red\x1b[0m\n\x1b[91mbright red\x1b[0m\n\x1b[1mbold\x1b[0m\n\x1b[3mitalic\x1b[0m"
                : Array.from({ length: lines() }, (_, i) => `line ${i + 1}`).join("\n"),
              running: true,
            },
          ]}
        />
      </View>
    </Window>
  );
});
