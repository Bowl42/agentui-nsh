// App-owned file selection supplies attachments; Composer owns eligibility, removal and submission.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = { title: "Composer files", noFiles: "No files", sent: "Sent" };
const classes = { root: "p-4 gap-4" };
mount(() => {
  const value = signal<ComposerValue>([]),
    files = signal(true),
    sent = signal("");
  return (
    <Window id="main" title={labels.title}>
      <View class={classes.root}>
        <Button onPress={() => files.set(false)}>{labels.noFiles}</Button>
        <Composer
          value={value()}
          onValueChange={value.set}
          oneLine={false}
          maxFiles={1}
          onAttach={
            files() ? () => value.set([...value(), { type: "attachment", id: "photo", name: "photo.png" }]) : undefined
          }
          onSubmit={(v) => {
            sent.set(JSON.stringify(v));
            value.set([]);
          }}
        />
        <Text>{`${labels.sent}: ${sent()}`}</Text>
      </View>
    </Window>
  );
});
