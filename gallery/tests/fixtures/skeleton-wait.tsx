// Delayed loading retains the source wait when reduced motion disables the fade.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Button, SkeletonGroup, Skeleton } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", group: "gap-2", line: "h-4 w-48" };
mount(() => {
  const mounted = signal(false);
  return (
    <Window id="main" title="Delayed loading">
      <View class={classes.root}>
        <Button onPress={() => mounted.set(!mounted())}>Toggle loading</Button>
        <If when={mounted()}>
          <SkeletonGroup testID="loading" label="Loading" class={classes.group}>
            <Skeleton class={classes.line} />
            <Skeleton class={classes.line} />
          </SkeletonGroup>
        </If>
      </View>
    </Window>
  );
});
