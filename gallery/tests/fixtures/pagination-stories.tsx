// Page-size selection and compact navigation retain independent controlled state.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Field, Label, Select, Pagination, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", row: "flex-row items-center justify-between gap-4", select: "w-20" };
mount(() => {
  const rows = signal("25"),
    page = signal(2),
    basic = signal(2);
  return (
    <Window id="main" title="Pagination stories" defaultSize={{ width: 700, height: 300 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          {/* agentui's Field is `w-full`; beside a full-width pagination CSS shrinks both, nsh's flex
              items do not shrink: the field takes its content's width here. */}
          <Field orientation="horizontal" class="w-auto">
            <Label htmlFor="rows">Rows per page</Label>
            <Select
              id="rows"
              class={classes.select}
              value={rows()}
              onChange={(e) => rows.set(String(e.value))}
              items={["10", "25", "50", "100"].map((value) => ({ value, title: value }))}
            />
          </Field>
          <Pagination
            compact
            accessibilityLabel="Compact pages"
            page={page()}
            totalPages={5}
            onChange={(e) => page.set(e.page)}
          />
        </View>
        <Text>Rows: {rows()}</Text>
        <Text>Page: {page()}</Text>
        <Pagination
          accessibilityLabel="Numbered pages"
          page={basic()}
          totalPages={10}
          onChange={(e) => basic.set(e.page)}
        />
        <Text>Numbered page: {basic()}</Text>
      </View>
    </Window>
  );
});
