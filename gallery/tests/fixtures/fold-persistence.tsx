// The application persists provider choices; separate project/location keys survive a new app instance.
import { mount, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { FoldProvider, useFold } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-2" };
function Choice(props: { name: string }) {
  const [open, setOpen] = useFold(props.name, true);
  return (
    <Button
      accessibilityState={{ expanded: open() }}
      onPress={() => setOpen(!open())}
    >{`${props.name}: ${open() ? "open" : "closed"}`}</Button>
  );
}
mount(() => {
  const saved = signal<Record<string, boolean> | null>(null);
  Storage.getItem("example-folds").then((value) => saved.set(value ? JSON.parse(value) : {}));
  return (
    <Window id="main" title="Persistent folds">
      <View class={classes.root}>
        <If when={saved() !== null}>
          <FoldProvider
            defaultValue={saved()!}
            onValueChange={(value) => {
              void Storage.setItem("example-folds", JSON.stringify(value));
            }}
          >
            <Choice name="project:acme" />
            <Choice name="location:examples" />
          </FoldProvider>
          <Text>Ready</Text>
        </If>
      </View>
    </Window>
  );
});
