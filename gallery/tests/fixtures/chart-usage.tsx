// Range and empty-state fixtures use the same composition as the gallery.
import { mount, signal, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "agentui-nsh/ui";
import { UsageChart } from "../../examples/usage-chart";
const classes = { root: "p-4 gap-4", controls: "flex-row gap-2", wide: "w-144", narrow: "w-80" };
mount(() => {
  const empty = signal(false),
    localized = signal(false);
  return (
    <Window id="main" title="Usage chart" defaultSize={{ width: 700, height: 800 }}>
      <Scroll>
        <View class={classes.root}>
          <View class={classes.controls}>
            <Button onPress={() => empty.set(!empty())}>Empty range</Button>
            <Button onPress={() => localized.set(!localized())}>Localized</Button>
          </View>
          <View class={localized() ? classes.narrow : classes.wide}>
            <UsageChart empty={empty()} locale={localized() ? "de-DE" : "en"} scale={localized() ? 100 : 1} />
          </View>
        </View>
      </Scroll>
    </Window>
  );
});
