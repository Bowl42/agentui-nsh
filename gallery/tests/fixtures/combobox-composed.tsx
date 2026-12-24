// Source popup search and inline checkbox stories with caller-owned group selection outside the list.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Combobox, Button, Text, DropdownMenu, DropdownMenuLabel, DropdownMenuItem } from "agentui-nsh/ui";
const root = "p-4 gap-4 w-96",
  row = "flex-row gap-2";
const items = [
  { value: "acme-large", title: "acme-large", group: "Acme" },
  { value: "acme-small", title: "acme-small", group: "Acme" },
  { value: "model-5", title: "model-5", group: "Models" },
  { value: "model-5-mini", title: "model-5-mini", group: "Models" },
  { value: "model-4", title: "model-4", group: "Models" },
];
mount(() => {
  const chosen = signal(["acme-small"]),
    query = signal("");
  const shown = () => items.filter((item) => item.title.includes(query()));
  return (
    <Window id="main" title="Composed choices">
      <View class={root}>
        <Combobox
          presentation="popup"
          accessibilityLabel="Tool"
          searchLabel="Search tools"
          inputTestID="popup-query"
          listLabel="Tools"
          defaultValue={["shell"]}
          items={[
            { value: "shell", title: "Shell" },
            { value: "linear", title: "Linear" },
          ]}
        />
        <View class={row}>
          <DropdownMenu trigger={<Button>Groups</Button>}>
            <DropdownMenuLabel>Choose shown models</DropdownMenuLabel>
            <Each of={[...new Set(shown().map((item) => item.group))]}>
              {(group) => (
                <DropdownMenuItem
                  role="menuitemcheckbox"
                  checked={shown()
                    .filter((item) => item.group === group())
                    .every((item) => chosen().includes(item.value))}
                  onSelect={() => {
                    const values = shown()
                      .filter((item) => item.group === group())
                      .map((item) => item.value);
                    const all = values.every((value) => chosen().includes(value));
                    chosen.set(
                      all
                        ? chosen().filter((value) => !values.includes(value))
                        : [...new Set([...chosen(), ...values])],
                    );
                  }}
                >
                  {group()}
                </DropdownMenuItem>
              )}
            </Each>
          </DropdownMenu>
        </View>
        <Combobox
          presentation="inline"
          multiple
          indicator="checkbox"
          items={items}
          value={chosen()}
          onChange={(e) => chosen.set(e.value)}
          query={query()}
          onQueryChange={(e) => query.set(e.query)}
          accessibilityLabel="Search models"
          inputTestID="inline-query"
          listLabel="Models"
        />
        <Text>{`${chosen().length} chosen`}</Text>
      </View>
    </Window>
  );
});
