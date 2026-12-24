// A caller supplies and clears its own suggested ending; no model request is made.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>(["Write the notes an"]),
    accepted = signal(false),
    sent = signal("");
  return (
    <Window id="main" title="Completion">
      <View class="p-4 gap-4">
        <Button
          onPress={() => {
            value.set(["```\ncode"]);
            accepted.set(false);
          }}
        >
          Code draft
        </Button>
        <Composer
          rich
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          completion={accepted() ? undefined : " list the breaking changes first"}
          onCompletionAccepted={() => accepted.set(true)}
          onSubmit={(v) => sent.set(JSON.stringify(v))}
        />
        <Text>{`Draft: ${JSON.stringify(value())}`}</Text>
        <Text>{`Sent: ${sent()}`}</Text>
      </View>
    </Window>
  );
});
