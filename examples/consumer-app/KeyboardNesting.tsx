// A button in a scroll view in another, one pair for each case of whose
// `keyboardShouldPersistTaps` decides: `ScrollArea` is the library's
// (handled), `Scroll` nsh's own with the value given. No scroll view is around
// the pairs: on Android it would be the outermost and decide for them all.
import { keyboardFrame, mount, Scroll, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Badge, Button, Input, ScrollArea } from "agentui/native";

mount(() => {
  const pressed = signal<string[]>([]);
  const button = (name: string) => (
    <Button testID={name} onPress={() => pressed.set([...pressed(), name])}>
      {name}
    </Button>
  );
  return (
    <Window id="main" title="Keyboard nesting">
      <View class="flex-1 gap-2 bg-background px-4 pt-16">
        <Input testID="field" accessibilityLabel="Note" />
        <View class="flex-row gap-1">
          <Badge>{keyboardFrame().height > 0 ? "keyboard up" : "keyboard down"}</Badge>
          <Badge variant="outline">{`presses: ${pressed().length}`}</Badge>
        </View>
        <ScrollArea class="h-14 flex-none">
          <ScrollArea class="h-12">{button("library-in-library")}</ScrollArea>
        </ScrollArea>
        <Scroll class="h-14 flex-none" keyboardShouldPersistTaps="handled">
          <ScrollArea class="h-12">{button("library-in-handled")}</ScrollArea>
        </Scroll>
        <Scroll class="h-14 flex-none" keyboardShouldPersistTaps="never">
          <ScrollArea class="h-12">{button("library-in-never")}</ScrollArea>
        </Scroll>
        <ScrollArea class="h-14 flex-none">
          <Scroll class="h-12" keyboardShouldPersistTaps="never">
            {button("never-in-library")}
          </Scroll>
        </ScrollArea>
        <Scroll class="h-14 flex-none" keyboardShouldPersistTaps="always">
          <Scroll class="h-12" keyboardShouldPersistTaps="never">
            {button("never-in-always")}
          </Scroll>
        </Scroll>
      </View>
    </Window>
  );
});
