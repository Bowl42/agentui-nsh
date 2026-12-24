// Gallery states for the toast pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, Toast, ToastStack, Toaster, toast } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const classes = { root: "items-start gap-6", states: "w-80 gap-4" };
function Demo() {
  const visible = signal(true);
  const top = signal(false);
  return (
    <View class={classes.root}>
      <Button testID="show-managed" onPress={() => toast("Workspace saved", { id: "workspace", timeout: 2000 })}>
        Show managed notification
      </Button>
      <Button testID="show-loading" onPress={() => toast("Saving workspace", { id: "workspace", variant: "loading" })}>
        Show loading notification
      </Button>
      <Button testID="dismiss-managed" onPress={() => toast.dismiss("workspace")}>
        Dismiss notification
      </Button>
      <Button
        onPress={() => {
          void toast
            .promise(new Promise<string>((resolve) => setTimeout(() => resolve("Workspace"), 500)), {
              loading: { title: "Saving workspace" },
              success: (name) => ({ title: `${name} saved` }),
              error: { title: "Could not save workspace" },
            })
            .catch(() => {});
        }}
      >
        Show promise notification
      </Button>
      <Button onPress={() => top.set(!top())}>Toggle top-end notifications</Button>
      <Toaster
        position={top() ? "top-end" : "bottom-end"}
        pinned={
          <If when={top()}>
            <Text>Notifications appear below this note.</Text>
          </If>
        }
      />
      <Section title="Notification states">
        <View class={classes.states}>
          {(["default", "success", "info", "warning", "error", "loading"] as const).map((variant) => (
            <Toast
              title={variant === "loading" ? "Saving…" : variant === "error" ? "Could not save" : "Changes saved"}
              description={variant === "error" ? "Try again when ready." : "Sample workspace settings."}
              variant={variant}
              transitionStatus="present"
            />
          ))}
        </View>
      </Section>
      <Section title="Dismissible">
        <If when={visible()} else={<Button onPress={() => visible.set(true)}>Show notification</Button>}>
          <ToastStack>
            <Toast
              title="Item removed"
              transitionStatus="present"
              onDismissRequest={() => visible.set(false)}
              action={
                <Button size="sm" variant="outline" onPress={() => visible.set(false)}>
                  Undo
                </Button>
              }
            />
          </ToastStack>
        </If>
      </Section>
    </View>
  );
}
export const page: Page = { id: "toast", title: "Toast", group: "ui", render: () => <Demo /> };
