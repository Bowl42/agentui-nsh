// Source skeleton shapes keep loading geometry without adding accessible controls.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Skeleton, Card, CardHeader, CardContent } from "agentui-nsh/ui";
const classes = {
  root: "p-4 gap-4",
  columns: "flex-row gap-6",
  column: "gap-4",
  row: "flex-row items-center gap-4",
  lines: "gap-2",
  text: "w-80 gap-2",
  form: "w-80 gap-7",
  field: "gap-3",
  table: "w-112 gap-2",
  line: "h-4",
  default: "h-4 w-48",
  circle: "size-10",
  name: "h-4 w-40",
  detail: "h-4 w-24",
  full: "h-4 w-full",
  short: "h-4 w-3/4",
  label: "h-4 w-20",
  control: "h-10 w-full",
  button: "h-9 w-24",
  firstCell: "h-4 flex-1",
  lastCell: "h-4 w-20",
  card: "w-80",
  cardTitle: "h-4 w-2/3",
  cardSubtitle: "h-4 w-1/2",
  square: "aspect-square w-full",
};
mount(() => (
  <Window id="main" title="Skeleton stories" defaultSize={{ width: 900, height: 800 }}>
    <View class={classes.root}>
      <Skeleton testID="default" class={classes.default} />
      <View class={classes.row}>
        <Skeleton testID="avatar" class={`rounded-full ${classes.circle}`} />
        <View class={classes.lines}>
          <Skeleton testID="avatar-name" class={classes.name} />
          <Skeleton testID="avatar-detail" class={classes.detail} />
        </View>
      </View>
      <View class={classes.columns}>
        <View class={classes.column}>
          <Card class={classes.card}>
            <CardHeader>
              <View class={classes.lines}>
                <Skeleton testID="card-title" class={classes.cardTitle} />
                <Skeleton testID="card-subtitle" class={classes.cardSubtitle} />
              </View>
            </CardHeader>
            <CardContent>
              <Skeleton testID="card-square" class={classes.square} />
            </CardContent>
          </Card>
          <View class={classes.text}>
            <Skeleton testID="line-1" class={classes.full} />
            <Skeleton testID="line-2" class={classes.full} />
            <Skeleton testID="line-3" class={classes.short} />
          </View>
        </View>
        <View class={classes.form}>
          <View class={classes.field}>
            <Skeleton testID="label-1" class={classes.label} />
            <Skeleton testID="control-1" class={classes.control} />
          </View>
          <View class={classes.field}>
            <Skeleton testID="label-2" class={classes.detail} />
            <Skeleton testID="control-2" class={classes.control} />
          </View>
          <Skeleton testID="submit" class={classes.button} />
        </View>
      </View>
      <View role="group" accessibilityLabel="Loading runs" accessibilityLiveRegion="polite" class={classes.table}>
        {[0, 1, 2].map((row) => (
          <View class={classes.row}>
            <Skeleton testID={`cell-${row}-0`} class={classes.firstCell} />
            <Skeleton testID={`cell-${row}-1`} class={classes.detail} />
            <Skeleton testID={`cell-${row}-2`} class={classes.lastCell} />
          </View>
        ))}
      </View>
    </View>
  </Window>
));
