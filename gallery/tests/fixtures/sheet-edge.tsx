// Opt-in edge sheet fixture keeps the three established sizes available for regression checks.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Sheet } from "agentui-nsh/ui";
// The TSX library's sizes (`size`, `topInset`, `contentSpacing`) are port-only: agentui's
// Sheet has none, so this fixture keeps the TSX library's Sheet.
const classes = { root: "p-4 gap-2", body: "h-250 shrink min-h-0" };
mount(() => {
  const inset = signal<number | undefined>(undefined);
  const side = signal<"bottom" | "right">("bottom");
  const open = signal(false),
    size = signal<"default" | "tall" | "full" | "edge">("default");
  return (
    <Window id="main" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        {(["default", "tall", "full", "edge"] as const).map((value) => (
          <Button
            onPress={() => {
              size.set(value);
              open.set(true);
            }}
          >
            {value}
          </Button>
        ))}
        <Button
          onPress={() => {
            inset.set(48);
            size.set("full");
            open.set(true);
          }}
        >
          pane
        </Button>
        <Button
          onPress={() => {
            side.set("right");
            inset.set(48);
            size.set("full");
            open.set(true);
          }}
        >
          side
        </Button>
        <Sheet
          topInset={inset()}
          title="Example sheet"
          side={side()}
          size={size()}
          open={open()}
          onOpenChange={(e) => open.set(e.open)}
          contentSpacing="none"
        >
          <View class={classes.body} testID="sheet-edge-body">
            <Button onPress={() => size.set(size() === "edge" ? "full" : "edge")}>Toggle expansion</Button>
          </View>
        </Sheet>
      </View>
    </Window>
  );
});
