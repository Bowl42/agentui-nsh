// Caller-owned transcription exercises native selection insertion and retry without microphone access.
import { signal, View } from "nsh";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { root: "gap-4", tools: "flex-row gap-2" };
const labels = {
  fail: "Fail next transcription",
  denied: "Deny microphone",
  missing: "Remove microphone",
  sent: "Sent",
  cancelled: "Cancelled",
  prompt: "Try a draft, then Voice input",
};
export function DictationDemo(props: { rich?: boolean }) {
  const value = signal<ComposerValue>([]);
  const fail = signal(false);
  const startError = signal("");
  const cancelled = signal(0);
  const sent = signal("");
  return (
    <View class={classes.root}>
      <View class={classes.tools}>
        <Button onPress={() => fail.set(true)}>{labels.fail}</Button>
        <Button onPress={() => startError.set("NotAllowedError")}>{labels.denied}</Button>
        <Button onPress={() => startError.set("NotFoundError")}>{labels.missing}</Button>
      </View>
      <Composer
        rich={props.rich}
        suggestions={[{ type: "mention", id: "app", label: "app.ts", trigger: "@" }]}
        value={value()}
        onValueChange={value.set}
        onSubmit={(v) => {
          sent.set(
            v
              .map((part) =>
                typeof part === "string"
                  ? part
                  : part.type === "mention"
                    ? part.label
                    : part.type === "link"
                      ? part.url
                      : part.type === "quote"
                        ? part.text
                        : part.name,
              )
              .join(""),
          );
          value.set([]);
        }}
        placeholder={labels.prompt}
        voiceInput={{
          level: 0.65,
          onStart: async () => {
            if (startError()) {
              const error = new Error("Example recorder failure");
              error.name = startError();
              startError.set("");
              throw error;
            }
          },
          onCancel: () => cancelled.set(cancelled() + 1),
          onFinish: async () => {
            if (fail()) {
              fail.set(false);
              throw new Error("Example transcription failure");
            }
            return "check acme";
          },
        }}
      />
      <Text>{`${labels.sent}: ${sent()}`}</Text>
      <Text>{`${labels.cancelled}: ${cancelled()}`}</Text>
    </View>
  );
}
export const page: Page = {
  id: "composer-dictation",
  title: "Composer dictation",
  group: "components",
  render: () => <DictationDemo />,
};
