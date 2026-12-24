// NativeSelect stories: grouped choices, compact sizes and Field associations.
// agentui's Field around the NativeSelect (both ported); agentui's Field describes nothing.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeSelect, Field, FieldLabel, FieldDescription, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
const items = [
  { value: "basic", title: "Basic", group: "Current" },
  { value: "pro", title: "Pro", group: "Current" },
  { value: "legacy", title: "Legacy", group: "Other", disabled: true },
];
mount(() => {
  const value = signal(""),
    changes = signal(0);
  return (
    <Window id="main" title="Native select stories" defaultSize={{ width: 640, height: 640 }}>
      <View class={classes.root}>
        <NativeSelect
          testID="model"
          accessibilityLabel="Model"
          items={items}
          onChange={(e) => {
            value.set(e.value ?? "");
            changes.set(changes() + 1);
          }}
        />
        <NativeSelect accessibilityLabel="Small model" size="sm" items={items} />
        <Field>
          <FieldLabel>Default model</FieldLabel>
          <NativeSelect items={items} />
          <FieldDescription>Used for new chats in this workspace.</FieldDescription>
        </Field>
        <NativeSelect disabled accessibilityLabel="Disabled model" items={items} />
        <Text>{`Selected: ${value()} Changes: ${changes()}`}</Text>
      </View>
    </Window>
  );
});
