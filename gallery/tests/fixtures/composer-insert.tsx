// External application actions insert ordered mention parts at the editor's retained caret.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerActions, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>(["Before after"]),
    sent = signal("");
  let actions: ComposerActions | undefined;
  return (
    <Window id="main" title="Insert draft parts">
      <View class="p-4 gap-4">
        <Button
          onPress={() =>
            actions?.insert([{ type: "mention", trigger: "@", id: "quote:1", label: "The build is green" }, " "])
          }
        >
          Quote a message
        </Button>
        <Composer
          rich
          value={value()}
          onValueChange={value.set}
          actions={(a) => (actions = a)}
          onSubmit={(v) => sent.set(JSON.stringify(v))}
        />
        <Text>{sent()}</Text>
      </View>
    </Window>
  );
});
