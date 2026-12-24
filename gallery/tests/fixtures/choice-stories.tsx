// Checkbox descriptions/groups and Radio descriptions, legends, grids and disabled groups.
// agentui's idiom: a FieldSet is named by its FieldLegend (HTML's legend; the TSX `label` is not
// agentui's); a field is
// disabled by its control.
// agentui's idiom: Labels name the controls (htmlFor, or around them); groups keep the value.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Button,
  Checkbox,
  Label,
  RadioGroup,
  RadioGroupItem,
  Field,
  FieldLabel,
  FieldDescription,
  FieldSet,
  FieldLegend,
  Text,
} from "agentui-nsh/ui";
const classes = {
  root: "p-4 gap-6",
  detail: "gap-1",
  row: "flex-row items-center gap-2",
  grid: "grid-cols-2 w-64",
  cell: "w-28 flex-row items-center gap-2",
};
mount(() => {
  const enabled = signal(false),
    tools = signal<string[]>([]),
    model = signal("balanced"),
    effort = signal("medium"),
    context = signal("medium"),
    disabledChanges = signal(0),
    locked = signal(true);
  return (
    <Window id="main" title="Choice stories" defaultSize={{ width: 900, height: 1000 }}>
      <View class={classes.root}>
        <Field>
          <Label htmlFor="notify">Enable notifications</Label>
          <Checkbox id="notify" checked={enabled()} onCheckedChange={(e) => enabled.set(e.checked)} />
          <FieldDescription>Receive updates when a run finishes.</FieldDescription>
        </Field>
        <FieldSet>
          <FieldLegend>Tools this agent may use</FieldLegend>
          {["Shell", "Web browser", "File system"].map((name) => (
            <View class={classes.row}>
              <Checkbox
                id={`tool-${name}`}
                checked={tools().includes(name)}
                onCheckedChange={(e) => tools.set(e.checked ? [...tools(), name] : tools().filter((n) => n !== name))}
              />
              <Label htmlFor={`tool-${name}`}>{name}</Label>
            </View>
          ))}
        </FieldSet>
        <RadioGroup accessibilityLabel="Model" value={model()} onValueChange={(e) => model.set(e.value)}>
          {[
            ["fast", "Fast", "Quick edits"],
            ["balanced", "Balanced", "Everyday work"],
            ["capable", "Capable", "Long runs"],
          ].map(([id, title, description]) => (
            <Label htmlFor={`model-${id}`}>
              <RadioGroupItem id={`model-${id}`} value={id} accessibilityLabel={title} />
              <View class={classes.detail}>
                <Text>{title}</Text>
                <Text tone="muted">{description}</Text>
              </View>
            </Label>
          ))}
        </RadioGroup>
        <FieldSet>
          <FieldLegend>Reasoning effort</FieldLegend>
          <RadioGroup accessibilityLabel="Effort" value={effort()} onValueChange={(e) => effort.set(e.value)}>
            {["high", "medium", "low"].map((id) => (
              <View class={classes.row}>
                <RadioGroupItem id={`effort-${id}`} value={id} />
                <Label htmlFor={`effort-${id}`}>{id}</Label>
              </View>
            ))}
          </RadioGroup>
        </FieldSet>
        <RadioGroup
          accessibilityLabel="Context window"
          class={classes.grid}
          value={context()}
          onValueChange={(e) => context.set(e.value)}
        >
          {["small", "medium", "large", "extra"].map((id) => (
            <View class={classes.cell}>
              <RadioGroupItem
                testID={`context:${id}`}
                value={id}
                accessibilityLabel={`Context ${id}`}
                focusStyle={{ opacity: 0.75 }}
              />
              <Text>{id}</Text>
            </View>
          ))}
        </RadioGroup>
        <RadioGroup
          accessibilityLabel="Disabled options"
          disabled={locked()}
          value="2"
          onValueChange={() => disabledChanges.set(disabledChanges() + 1)}
        >
          {[1, 2, 3].map((n) => (
            <View class={classes.row}>
              <RadioGroupItem value={String(n)} accessibilityLabel={`Option ${n}`} disabled={n === 3} />
              <Text>{`Option ${n}`}</Text>
            </View>
          ))}
        </RadioGroup>
        <Button testID="unlock" onPress={() => locked.set(false)}>
          Enable options
        </Button>
        <Text>{`Changes: ${disabledChanges()}`}</Text>
      </View>
    </Window>
  );
});
