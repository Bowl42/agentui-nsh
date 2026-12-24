// Independent reactions use filled icon silhouettes without a filled button surface.
// agentui\'s idiom: the group holds the pressed values; the icon is a child (the TSX library\'s
// `icon` and `fillIconWhenPressed` are not agentui\'s; its icon fill on press is not taken).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Icon, ToggleGroup, ToggleGroupItem } from "agentui-nsh/ui";
const classes = { root: "p-6", reaction: "aria-pressed:bg-transparent dark:aria-pressed:bg-transparent" };
mount(() => {
  const selected = signal<string[]>([]);
  return (
    <Window id="main" title="Reactions" defaultSize={{ width: 420, height: 160 }}>
      <View class={classes.root}>
        <ToggleGroup
          accessibilityLabel="Reactions"
          variant="outline"
          spacing={2}
          size="sm"
          multiple
          value={selected()}
          onValueChange={(e) => selected.set(e.value)}
        >
          {(
            [
              { label: "Star", icon: "Star" },
              { label: "Heart", icon: "Favourite" },
              { label: "Bookmark", icon: "Bookmark02" },
            ] as const
          ).map((item) => (
            <ToggleGroupItem class={classes.reaction} value={item.label}>
              <Icon name={item.icon} />
              {item.label}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      </View>
    </Window>
  );
});
