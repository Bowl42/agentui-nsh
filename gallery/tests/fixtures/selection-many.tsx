// Two hundred native regions keep stable children while their one active action surface changes.
import { mount, signal, View, Scroll, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { SelectionActions, SelectionQuote } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const refs = new Map<number, ViewRef>();
  const quoted = signal("");
  let mounts = 0;
  function Answer(props: { index: number }) {
    mounts++;
    return <Text>{`Answer ${props.index + 1}, a few words to select.`}</Text>;
  }
  return (
    <Window id="main" title="Many selection regions">
      <View class="flex-1 p-4 gap-4">
        <Button
          onPress={() => {
            refs.get(120)?.reveal();
            refs.get(120)?.selectAll();
          }}
        >
          Select answer 121
        </Button>
        <Button
          onPress={() => {
            refs.get(7)?.reveal();
            refs.get(7)?.selectAll();
          }}
        >
          Select answer 8
        </Button>
        <Button onPress={() => quoted.set(`Mounts ${mounts}`)}>Read mounts</Button>
        <Text>{quoted()}</Text>
        <Scroll class="flex-1">
          <Each of={Array.from({ length: 200 }, (_, i) => i)}>
            {(i) => (
              <SelectionActions
                ref={(ref) => refs.set(i(), ref)}
                testID={`answer:${i()}`}
                actions={<SelectionQuote onQuote={(s) => quoted.set(s.text)} />}
              >
                <Answer index={i()} />
              </SelectionActions>
            )}
          </Each>
        </Scroll>
      </View>
    </Window>
  );
});
