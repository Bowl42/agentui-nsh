// A focus probe uses opacity because the test API exposes window focus only.
// agentui's idiom: the group keeps the value; each item stands for one and a Label names it.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Label, RadioGroup, RadioGroupItem, Text } from "agentui-nsh/ui";
const classes = { row: "flex-row items-center gap-2" };
mount(() => {
  const value = signal("basic");
  return (
    <Window id="main" title="Radio focus fixture" defaultSize={{ width: 640, height: 480 }}>
      <View class="gap-4 p-4">
        <RadioGroup accessibilityLabel="Plan" value={value()} onValueChange={(e) => value.set(e.value)}>
          <View class={classes.row}>
            <RadioGroupItem testID="basic" id="basic" value="basic" focusStyle={{ opacity: 0.75 }} />
            <Label htmlFor="basic">Basic</Label>
          </View>
          <View class={classes.row}>
            <RadioGroupItem testID="pro" id="pro" value="pro" focusStyle={{ opacity: 0.75 }} />
            <Label htmlFor="pro">Pro</Label>
          </View>
        </RadioGroup>
        <Text>{`Selected: ${value()}`}</Text>
      </View>
    </Window>
  );
});
