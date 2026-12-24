// Caller-fed remote frames and protocol events; no network connection is made by this page.
import { View, signal } from "nsh";
import { BrowserRemotePage, type BrowserRemote, type BrowserRemoteInput } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = {
  root: "gap-2",
  controls: "flex-row flex-wrap gap-2",
  frame: "h-96 border border-border rounded-(--radius-xl) overflow-hidden",
  surface: "flex-1 bg-background p-6 gap-4",
  heading: "bg-muted p-4 rounded-(--radius-lg)",
};
export const page: Page = {
  id: "browser-remote",
  title: "Browser remote",
  group: "components",
  render: () => {
    const remote = signal<BrowserRemote>({});
    const received = signal<BrowserRemoteInput[]>([]);
    const tick = signal(1);
    const copied = signal("");
    const locked = signal(false);
    const show = () =>
      remote.set({
        ...remote(),
        frame: {
          width: 800,
          height: 480,
          ready: true,
          surface: (
            <View class={classes.surface}>
              <View class={classes.heading}>
                <Text size="display">{`acme frame ${tick()}`}</Text>
              </View>
              <Text>Plans for your team</Text>
            </View>
          ),
        },
      });
    const receive = (input: BrowserRemoteInput) => {
      received.set([...received().slice(-7), input]);
      if (input.type === "dialog") remote.set({ ...remote(), dialog: undefined });
      if (input.type === "select" || input.type === "select-cancel") remote.set({ ...remote(), select: undefined });
    };
    return (
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button variant="outline" onPress={show}>
            Show frame
          </Button>
          <Button
            variant="outline"
            onPress={() => {
              tick.set(tick() + 1);
              show();
            }}
          >
            Next frame
          </Button>
          <Button
            variant="outline"
            onPress={() =>
              remote.set({ ...remote(), dialog: { type: "prompt", message: "Team name", defaultText: "acme" } })
            }
          >
            Prompt
          </Button>
          <Button
            variant="outline"
            onPress={() =>
              remote.set({ ...remote(), dialog: { type: "beforeunload", message: "Changes may not be saved." } })
            }
          >
            Before unload
          </Button>
          <Button
            variant="outline"
            onPress={() =>
              remote.set({
                ...remote(),
                select: {
                  box: { x: 24, y: 112, width: 160, height: 40 },
                  options: [
                    { value: "month", label: "Monthly", selected: true },
                    { value: "year", label: "Yearly" },
                    { value: "life", label: "Lifetime", disabled: true },
                  ],
                },
              })
            }
          >
            Select plan
          </Button>
          <Button variant="outline" onPress={() => locked.set(!locked())}>
            {locked() ? "Unlock input" : "Lock input"}
          </Button>
          <Button variant="outline" onPress={() => received.set([])}>
            Clear events
          </Button>
        </View>
        <View class={classes.frame}>
          <BrowserRemotePage
            title="Remote page"
            host="example.com"
            remote={remote()}
            inert={locked()}
            onInput={receive}
            copySelection={(action) => {
              copied.set(`Selection ${action} requested`);
              return { text: Promise.resolve("Pro plan"), formats: Promise.resolve({ html: "<b>Pro</b> plan" }) };
            }}
            shortcut={(e) => (e.modifiers.control || e.modifiers.platform) && e.key === "k"}
          />
        </View>
        <Text>{copied()}</Text>
        <Text testID="remote-events">{JSON.stringify(received())}</Text>
      </View>
    );
  },
};
