// Native radio owns the whole source choice card, including its description and padding.
// agentui's idiom (ChoiceCards): a Label around the item and its texts takes the card's presses.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Label, RadioGroup, RadioGroupItem, Text, Field, FieldLabel, FieldError } from "agentui-nsh/ui";
const classes = {
  root: "p-6 gap-6",
  group: "w-80",
  card: "items-start rounded-xl border border-border p-4",
  content: "flex-1 gap-1",
  row: "flex-row items-center gap-2",
};
mount(() => {
  const selected = signal("Team"),
    notify = signal("Email only");
  return (
    <Window id="main" title="Radio cards" defaultSize={{ width: 600, height: 600 }}>
      <View class={classes.root}>
        <RadioGroup
          accessibilityLabel="Plan"
          class={classes.group}
          value={selected()}
          onValueChange={(e) => selected.set(e.value)}
        >
          {[
            ["Solo", "One seat, for one person's work."],
            ["Team", "Shared projects, for up to ten people."],
            ["Company", "Single sign-on and audit logs."],
          ].map(([name, description]) => (
            <Label htmlFor={`plan-${name}`} class={classes.card}>
              <View class={classes.content}>
                <Text weight="medium">{name}</Text>
                <Text tone="muted">{description}</Text>
              </View>
              <RadioGroupItem
                id={`plan-${name}`}
                value={name}
                testID={name}
                accessibilityLabel={name}
                focusStyle={{ opacity: 0.75 }}
              />
            </Label>
          ))}
        </RadioGroup>
        <Text>{`Selected: ${selected()}`}</Text>
        <Field invalid>
          <FieldLabel>Notify me</FieldLabel>
          <RadioGroup value={notify()} onValueChange={(e) => notify.set(e.value)}>
            {["Email only", "Push only", "Email and push"].map((name) => (
              <View class={classes.row}>
                <RadioGroupItem invalid value={name} accessibilityLabel={name} />
                <Text>{name}</Text>
              </View>
            ))}
          </RadioGroup>
          <FieldError>Choose a notification method.</FieldError>
        </Field>
      </View>
    </Window>
  );
});
