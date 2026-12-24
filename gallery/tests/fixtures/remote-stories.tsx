// Caller-owned Canvas and decoded images provide remote frames without a transport.
import { mount, View, Canvas, cleanup, signal, token, Clipboard, pixelRatio } from "nsh";
import { Window } from "nsh/desktop";
import { BrowserRemotePage, type BrowserRemote, type BrowserRemoteInput } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
const classes = { canvas: "flex-1", root: "flex-1 gap-2 p-4", controls: "flex-row gap-2" };
mount(() => {
  const shortcut = signal(false);
  const compact = signal(false);
  let bounceTimer: ReturnType<typeof setTimeout> | undefined;
  const bounceResize = () => {
    if (bounceTimer !== undefined) return;
    const original = compact();
    compact.set(!original);
    bounceTimer = setTimeout(() => {
      compact.set(original);
      bounceTimer = undefined;
    }, 20);
  };
  cleanup(() => {
    if (bounceTimer !== undefined) clearTimeout(bounceTimer);
  });
  const remote = signal<BrowserRemote>({}),
    events = signal<BrowserRemoteInput[]>([]),
    copies = signal<string[]>([]),
    empty = signal(false);
  const picture = () => remote.set({ frame: { width: 800, height: 480, src: comparisonPicture(800, 480) } });
  const canvas = () =>
    remote.set({
      frame: {
        width: 800,
        height: 480,
        ready: true,
        surface: (
          <Canvas
            testID="caller-canvas"
            class={classes.canvas}
            draw={(cx, size) => {
              cx.fillStyle = token("muted");
              cx.fillRect(0, 0, size.width, size.height);
            }}
          />
        ),
      },
    });
  return (
    <Window id="main" title="Remote stories">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button onPress={picture}>Picture</Button>
          <Button onPress={() => shortcut.set(true)}>Own shortcut</Button>
          <Button onPress={canvas}>Canvas</Button>
          <Button
            onPress={() =>
              remote.set({
                frame: {
                  width: 800,
                  height: 480,
                  ready: false,
                  surface: (
                    <View testID="pending-canvas" class={classes.canvas}>
                      <Text>Next surface</Text>
                    </View>
                  ),
                },
              })
            }
          >
            Pending canvas
          </Button>
          <Button
            onPress={() => {
              const frame = remote().frame;
              if (frame?.surface) remote.set({ frame: { ...frame, ready: true } });
            }}
          >
            Ready canvas
          </Button>
          <Button
            onPress={() => {
              empty.set(true);
              void Clipboard.writeText("Existing selection");
            }}
          >
            Empty selection
          </Button>
        </View>
        <View class={classes.controls}>
          <Button onPress={() => compact.set(!compact())}>Resize</Button>
          <Button onPress={bounceResize}>Bounce resize</Button>
        </View>
        <Text class={compact() ? "h-16" : "h-6"}>{`DPR ${pixelRatio()}`}</Text>
        <Text testID="copy-calls">{JSON.stringify(copies())}</Text>
        <BrowserRemotePage
          title="Browser"
          remote={remote()}
          onInput={(event) => events.set([...events().slice(-19), event])}
          shortcut={shortcut() ? () => true : undefined}
          copySelection={(action) => {
            copies.set([...copies(), `browser:${action}`]);
            return { text: Promise.resolve(empty() ? undefined : "Pro plan") };
          }}
        />
        <Text class="h-6" testID="input-events">{JSON.stringify(events())}</Text>
      </View>
    </Window>
  );
});
