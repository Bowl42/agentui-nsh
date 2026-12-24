// Disabled entry points share the public actions object and never invoke the caller's picker.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerActions } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const picked = signal(0);
  let actions: ComposerActions | undefined;
  return (
    <Window id="main" title="Disabled composer">
      <View class="p-4 gap-4">
        <Composer
          disabled
          oneLine={false}
          value={[]}
          placeholder="Ask anything"
          onValueChange={() => {}}
          onSubmit={() => {}}
          onAttach={() => picked.set(picked() + 1)}
          actions={(a) => (actions = a)}
        />
        <Button onPress={() => actions?.pickFiles()}>Pick externally</Button>
        <Text>{`Picked: ${picked()}`}</Text>
      </View>
    </Window>
  );
});
