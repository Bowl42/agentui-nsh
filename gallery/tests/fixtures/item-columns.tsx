// Shared intrinsic columns continue through group labels and collapse at container breakpoints.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ItemGroup, ItemGroupLabel, Item, ItemContent, ItemTitle, ItemMeta } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-6", wide: "w-160", medium: "w-120", narrow: "w-100" };
const rows = [
  { title: "Review example", cost: "$0.42", time: "2m" },
  { title: "Build acme", cost: "$12.08", time: "1h" },
  { title: "Read docs", cost: "$3.10", time: "23h" },
];
mount(() => (
  <Window id="main" title="Item columns" defaultSize={{ width: 900, height: 850 }}>
    <View class={classes.root}>
      <ItemGroup testID="shared" columns={2} class={classes.wide}>
        <ItemGroupLabel testID="label-first">Today</ItemGroupLabel>
        {rows.map((row, i) => (
          <>
            <If when={i === 2}>
              <ItemGroupLabel testID="label-second">Yesterday</ItemGroupLabel>
            </If>
            <Item testID={`row-${i}`} size="sm">
              <ItemContent>
                <ItemTitle testID={`title-${i}`}>{row.title}</ItemTitle>
              </ItemContent>
              <ItemMeta testID={`cost-${i}`}>{row.cost}</ItemMeta>
              <ItemMeta testID={`time-${i}`}>{row.time}</ItemMeta>
            </Item>
          </>
        ))}
      </ItemGroup>
      {[
        { width: 640, class: classes.wide },
        { width: 480, class: classes.medium },
        { width: 400, class: classes.narrow },
      ].map((view) => (
        <ItemGroup columns={3} testID={`group-${view.width}`} class={view.class}>
          <Item testID={`at-${view.width}`} size="sm">
            <ItemContent>
              <ItemTitle>Review example</ItemTitle>
            </ItemContent>
            <ItemMeta testID={`branch-${view.width}`} hideBelow="md">
              main
            </ItemMeta>
            <ItemMeta testID={`cost-${view.width}`} hideBelow="lg">
              $0.42
            </ItemMeta>
            <ItemMeta testID={`time-${view.width}`}>2m</ItemMeta>
          </Item>
        </ItemGroup>
      ))}
    </View>
  </Window>
));
