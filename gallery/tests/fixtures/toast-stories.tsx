// Toast action, severity, promise settlement and pinned top-end stories.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Text, Toaster, toast } from "agentui-nsh/ui";
const classes = { root: "p-4 items-start gap-4", pinned: "rounded-(--radius-xl) bg-popover p-3" };
mount(() => {
  const top = signal(false),
    actions = signal(0),
    outcome = signal("");
  let resolve: ((value: string) => void) | undefined, reject: ((reason: unknown) => void) | undefined;
  const start = () => {
    void toast
      .promise(
        new Promise<string>((yes, no) => {
          resolve = yes;
          reject = no;
        }),
        {
          loading: { title: "Starting run", id: "run", testID: "run-toast" },
          success: (value) => ({ title: `${value} finished`, testID: "run-toast" }),
          error: { title: "The run failed", testID: "run-toast" },
        },
      )
      .then(
        (value) => outcome.set(value),
        () => outcome.set("rejected"),
      );
  };
  return (
    <Window id="main" title="Toast stories" defaultSize={{ width: 800, height: 640 }}>
      <View class={classes.root}>
        <Button
          testID="archive"
          onPress={() =>
            toast("Chat archived", {
              id: "archive",
              timeout: 0,
              action: (
                <Button
                  testID="undo"
                  onPress={() => {
                    actions.set(actions() + 1);
                    toast.dismiss("archive");
                    toast("Chat restored");
                  }}
                >
                  Undo
                </Button>
              ),
            })
          }
        >
          Archive chat
        </Button>
        <Button testID="start" onPress={start}>
          Start run
        </Button>
        <Button testID="resolve" onPress={() => resolve?.("Deploy agent")}>
          Resolve run
        </Button>
        <Button testID="reject" onPress={() => reject?.(new Error("Sample failure"))}>
          Reject run
        </Button>
        {(["success", "info", "warning", "error"] as const).map((variant) => (
          <Button
            testID={variant}
            onPress={() =>
              toast(`A ${variant} toast`, { id: variant, variant, timeout: 0, closeLabel: `Dismiss ${variant}` })
            }
          >
            {variant}
          </Button>
        ))}
        <Button testID="top" onPress={() => top.set(true)}>
          Top end
        </Button>
        <Button testID="copy" onPress={() => toast("Copied the link", { testID: "copied", timeout: 0 })}>
          Copy link
        </Button>
        <Text>{`Actions: ${actions()} Result: ${outcome()}`}</Text>
      </View>
      <Toaster
        position={top() ? "top-end" : "bottom-end"}
        insetEnd={top() ? 100 : 0}
        pinned={
          <If when={top()}>
            <View testID="pinned" class={classes.pinned}>
              <Text>Allow notifications to hear when a run ends.</Text>
            </View>
          </If>
        }
      />
    </Window>
  );
});
