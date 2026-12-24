// Native rich editor fences in a controlled draft; buttons supply source caret scenarios.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", tools: "flex-row gap-2" };
const labels = { title: "Code fences", existing: "Existing close", tildes: "Tildes", sent: "Sent", draft: "Draft" };
mount(() => {
  const value = signal<ComposerValue>([]),
    sent = signal(""),
    attached = signal(false);
  return (
    <Window id="main" title={labels.title}>
      <View class={classes.root}>
        <View class={classes.tools}>
          <Button onPress={() => value.set(["```\na\nb\n```\nprose"])}>Tab example</Button>
          <Button onPress={() => value.set(["~~~~ts\ncode\n \n\t\n~~~~"])}>{labels.existing}</Button>
          <Button onPress={() => value.set(["  ~~~~ts\ncode\n\n"])}>{labels.tildes}</Button>
        </View>
        <Composer
          onAttach={() => attached.set(true)}
          rich
          value={value()}
          onValueChange={value.set}
          onSubmit={(v) => {
            sent.set(v.join(""));
            value.set([]);
          }}
        />
        <Text>{attached() ? "Attach requested" : "No attach requested"}</Text>
        <Text>{`${labels.sent}: ${sent()}`}</Text>
        <Text>{`${labels.draft}: ${value().join("")}`}</Text>
      </View>
    </Window>
  );
});
