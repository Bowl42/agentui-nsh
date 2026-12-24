// Native switch content is its full hit target, replacing a browser label wrapper.
// agentui's idiom: a Label around the switch and its texts (ChoiceCard), or beside it (htmlFor).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Label, Switch, Text, Field, FieldDescription } from "agentui-nsh/ui";
const classes = {
  root: "p-4 gap-6",
  card: "w-96 border border-border rounded-(--radius-lg) p-3",
  words: "flex-1 gap-1",
};
mount(() => {
  const approved = signal(false),
    stream = signal(true),
    changes = signal(0);
  return (
    <Window id="main" title="Switch stories" defaultSize={{ width: 600, height: 400 }}>
      <View class={classes.root}>
        <Field>
          <Label htmlFor="approve" class={classes.card}>
            <View class={classes.words}>
              <Text weight="medium">Auto-approve read-only tools</Text>
              <FieldDescription>Tools that cannot change files or send data run without asking.</FieldDescription>
            </View>
            <Switch
              testID="approve"
              id="approve"
              accessibilityLabel="Auto-approve read-only tools"
              checked={approved()}
              onCheckedChange={(e) => {
                approved.set(e.checked);
                changes.set(changes() + 1);
              }}
            />
          </Label>
        </Field>
        <View class="flex-row items-center gap-2">
          <Switch
            testID="stream"
            id="stream"
            accessibilityLabel="Stream responses"
            checked={stream()}
            onCheckedChange={(e) => stream.set(e.checked)}
          />
          <Label htmlFor="stream">Stream responses</Label>
        </View>
        <Text>Changes: {changes()}</Text>
      </View>
    </Window>
  );
});
