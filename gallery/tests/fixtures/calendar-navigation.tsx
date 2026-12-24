// Native calendar range selection and month/year navigation keep date selection independent.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { type CalendarValue } from "nsh/base";
import { Calendar, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", single: "w-64", range: "w-128" };
mount(() => {
  const selected = signal<CalendarValue>("2026-06-12"),
    range = signal<CalendarValue>(["2026-06-08", "2026-06-19"]);
  return (
    <Window id="main" title="Calendar navigation" defaultSize={{ width: 800, height: 800 }}>
      <View class={classes.root}>
        <Calendar testID="single" class={classes.single} value={selected()} onChange={(e) => selected.set(e.value)} />
        <Text>{`Selected: ${selected()}`}</Text>
        <Calendar
          testID="range"
          class={classes.range}
          numberOfMonths={2}
          range
          value={range()}
          onChangeStart={(e) => range.set(e.value)}
          onChange={(e) => range.set(e.value)}
        />
        <Text>{`Range: ${JSON.stringify(range())}`}</Text>
      </View>
    </Window>
  );
});
