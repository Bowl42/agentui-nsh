// A long native cover keeps its search fixed while the list scrolls above a keyboard.
import { PhoneMetrics } from "./phone-metrics";
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CoverPage } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
const classes = { rows: "gap-2 p-4", row: "h-10 justify-center" };
mount(() => {
  const open = signal(false);
  return (
    <Window id="main" title="Cover keyboard">
      <View class="flex-1 bg-background">
        <PhoneMetrics />
        <Button onPress={() => open.set(true)}>Add people</Button>
        <CoverPage
          testID="cover"
          open={open()}
          onOpenChange={open.set}
          title="Add people"
          search={<Input testID="search" accessibilityLabel="Search people" />}
        >
          <View class={classes.rows}>
            <Each of={Array.from({ length: 40 }, (_, i) => i + 1)}>
              {(n) => (
                <View class={classes.row}>
                  <Text>{`Teammate ${n()}`}</Text>
                </View>
              )}
            </Each>
          </View>
        </CoverPage>
      </View>
    </Window>
  );
});
