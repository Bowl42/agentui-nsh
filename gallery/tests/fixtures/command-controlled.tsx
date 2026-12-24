// Controlled command highlights retain stable values across filtering, paging and remounts.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Command, Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", command: "w-80", row: "flex-row gap-2" };
const hits = Array.from({ length: 35 }, (_, i) => ({ id: `result-${i + 1}`, label: `Result ${i + 1}` }));
mount(() => {
  const value = signal("result-1"),
    count = signal(35),
    version = signal(0),
    shown = signal(true),
    controlled = signal(true),
    selected = signal("");
  const remount = () => {
    shown.set(false);
    setTimeout(() => shown.set(true), 0);
  };
  return (
    <Window id="main" title="Controlled commands" defaultSize={{ width: 800, height: 650 }}>
      <View class={classes.root}>
        <If when={shown()}>
          <Command
            autoFocus
            class={classes.command}
            searchAccessibilityLabel="Search results"
            filterable={false}
            items={[
              ...hits.slice(0, count()).map((item) => ({ ...item, label: version() ? item.label : item.label })),
              ...(count() < 35 ? [{ id: "more", label: "Show more" }] : []),
            ]}
            value={controlled() ? value() : undefined}
            defaultValue={value()}
            onValueChange={value.set}
            onSelect={(e) => {
              if (e.id === "more") count.set(35);
              else selected.set(e.id);
            }}
          />
        </If>
        <Text>{`Preview: ${value()}`}</Text>
        <Text>{`Chosen: ${selected()}`}</Text>
        <View class={classes.row}>
          <Button onPress={() => value.set("result-3")}>Choose third</Button>
          <Button
            onPress={() => {
              count.set(20);
              value.set("result-1");
              remount();
            }}
          >
            Paged
          </Button>
          <Button onPress={remount}>Remount</Button>
          <Button
            onPress={() => {
              controlled.set(false);
              remount();
            }}
          >
            Uncontrolled
          </Button>
          <Button onPress={() => version.set(version() + 1)}>Reload</Button>
        </View>
      </View>
    </Window>
  );
});
