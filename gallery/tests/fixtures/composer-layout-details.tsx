// Joined shelves and caller shortcuts share the same composer actions.
import { mount, signal, View, keymap } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerShelf, ComposerShelfBar, type ComposerValue, type ComposerActions } from "agentui-nsh";
import { Icon, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]),
    calls = signal(0);
  let actions: ComposerActions | undefined;
  keymap.bind("ctrl+u", () => actions?.pickFiles(), { when: "always", overFocused: true });
  return (
    <Window id="main" title="Composer layout">
      <View class="p-4 gap-4">
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          oneLine={false}
          maxFiles={1}
          actions={(next) => {
            actions = next;
          }}
          onAttach={() => {
            calls.set(calls() + 1);
            value.set([{ type: "attachment", id: "notes", name: "notes.pdf" }]);
          }}
          shelves={
            <>
              <ComposerShelf testID="upper" last={false}>
                <ComposerShelfBar
                  icon={
                    <View testID="shelf-icon">
                      <Icon name="Laptop" />
                    </View>
                  }
                >
                  Working in a sandbox
                </ComposerShelfBar>
              </ComposerShelf>
              <ComposerShelf testID="lower" first={false}>
                <ComposerShelfBar>Usage limit nearly reached</ComposerShelfBar>
              </ComposerShelf>
            </>
          }
        />
        <Text>{`Picker calls: ${calls()}`}</Text>
      </View>
    </Window>
  );
});
