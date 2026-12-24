// Caller-owned asynchronous search states over the native rich suggestion plugin.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = { title: "Suggestion search", loading: "Loading", failed: "Failed", ready: "Ready", sent: "Sent" };
const classes = { root: "p-4 gap-4", controls: "flex-row gap-2" };
mount(() => {
  const value = signal<ComposerValue>([]),
    status = signal<"ready" | "loading" | "failed">("ready"),
    sent = signal("");
  const executed = signal<string[]>([]),
    stops = signal(0);
  return (
    <Window id="main" title={labels.title}>
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button onPress={() => status.set("loading")}>{labels.loading}</Button>
          <Button onPress={() => status.set("failed")}>{labels.failed}</Button>
          <Button onPress={() => status.set("ready")}>{labels.ready}</Button>
        </View>
        <Composer
          rich
          value={value()}
          onValueChange={value.set}
          suggestionStatus={status()}
          status="running"
          followUps
          onStop={() => stops.set(stops() + 1)}
          suggestionTitles={{ "@": "Files", "#": "Conversations", "/": "Commands" }}
          suggestions={[
            { type: "mention", id: "app", trigger: "@", label: "app.ts" },
            { type: "mention", id: "readme", trigger: "@", label: "README.md" },
            { type: "mention", id: "flaky", trigger: "#", label: "Flaky test" },
            {
              type: "mention",
              id: "clear",
              trigger: "/",
              label: "clear",
              execute: () => executed.set([...executed(), "clear"]),
            },
            {
              type: "mention",
              id: "compact",
              trigger: "/",
              label: "compact",
              detail: "38%",
              execute: () => executed.set([...executed(), "compact"]),
            },
            { type: "mention", id: "review", trigger: "/", label: "review" },
          ]}
          onSubmit={(v) => {
            sent.set(
              v
                .map((p) =>
                  typeof p === "string"
                    ? p
                    : p.type === "mention"
                      ? p.label
                      : p.type === "link"
                        ? p.url
                        : p.type === "quote"
                          ? p.text
                          : p.name,
                )
                .join(""),
            );
            value.set([]);
          }}
        />
        <Text>{`${labels.sent}: ${sent()}`}</Text>
        <Text>{`Executed: ${executed().join(",")}; Stops: ${stops()}`}</Text>
      </View>
    </Window>
  );
});
