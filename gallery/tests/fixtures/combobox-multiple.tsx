// Isolates native multiple-value display from the caller's controlled empty query.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Combobox, Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-96" };
const items = [
  { value: "shell", title: "Shell" },
  { value: "git", title: "GitHub" },
];
mount(() => {
  const selected = signal(["shell"]),
    query = signal("");
  return (
    <Window id="main" title="Multiple query probe" defaultSize={{ width: 650, height: 500 }}>
      <View class={classes.root}>
        <Combobox
          multiple
          accessibilityLabel="Tools"
          inputTestID="tools"
          items={items}
          value={selected()}
          query={query()}
          onChange={(e) => {
            selected.set(e.value);
            query.set("");
          }}
          onQueryChange={(e) => query.set(e.query)}
        />
        <Button onPress={() => query.set("")}>Clear query</Button>
        <Text>{`Query: ${query()}`}</Text>
        <Text>{`Selected: ${selected().join(",")}`}</Text>
      </View>
    </Window>
  );
});
