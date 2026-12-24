// ToggleGroup story fixtures keep native roving focus and app-owned selection.
// agentui's idiom: the group holds the pressed values (`value`, `multiple`, `onValueChange`) and
// its `orientation`; each item has a `value` (the TSX library's per-item `pressed` and `axis` are not agentui's).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ToggleGroup, ToggleGroupItem, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
mount(() => {
  const selected = signal<string[]>([]),
    vertical = signal<string[]>([]),
    sort = signal("Newest"),
    weight = signal("Normal");
  return (
    <Window id="main" title="Toggle group stories" defaultSize={{ width: 700, height: 750 }}>
      <View class={classes.root}>
        <ToggleGroup
          multiple
          accessibilityLabel="Text style"
          value={selected()}
          onValueChange={(e) => selected.set(e.value)}
        >
          {["Bold", "Italic", "Underline"].map((name) => (
            <ToggleGroupItem testID={name} accessibilityLabel={name} focusStyle={{ opacity: 0.75 }} value={name}>
              {name}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <ToggleGroup
          multiple
          orientation="vertical"
          accessibilityLabel="Vertical style"
          value={vertical()}
          onValueChange={(e) => vertical.set(e.value)}
        >
          {["Bold", "Italic", "Underline"].map((name) => (
            <ToggleGroupItem
              testID={`vertical-${name}`}
              accessibilityLabel={name}
              focusStyle={{ opacity: 0.75 }}
              value={name}
            >
              {name}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <ToggleGroup
          accessibilityLabel="Sort chats"
          value={[sort()]}
          onValueChange={(e) => e.value.length && sort.set(e.value[0])}
        >
          {["Newest", "Oldest", "Most active"].map((name) => (
            <ToggleGroupItem testID={name} size="sm" variant="outline" focusStyle={{ opacity: 0.75 }} value={name}>
              {name}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <ToggleGroup
          accessibilityLabel="Font weight"
          value={[weight()]}
          onValueChange={(e) => e.value.length && weight.set(e.value[0])}
        >
          {["Light", "Normal", "Medium", "Bold"].map((name) => (
            <ToggleGroupItem testID={`weight-${name}`} size="lg" variant="outline" value={name}>
              {name}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <Text>font-{weight().toLowerCase()}</Text>
        {(["sm", "default", "lg"] as const).map((size) => (
          <ToggleGroup accessibilityLabel={`Position ${size}`} defaultValue={["top"]}>
            <ToggleGroupItem testID={`size-${size}`} size={size} variant="outline" value="top">
              Top
            </ToggleGroupItem>
            <ToggleGroupItem size={size} variant="outline" value="bottom">
              Bottom
            </ToggleGroupItem>
          </ToggleGroup>
        ))}
      </View>
    </Window>
  );
});
