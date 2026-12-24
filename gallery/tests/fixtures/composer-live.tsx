// Controlled recognizer words exercise the saved native caret without audio access.
import { mount, signal, View, keymap } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue, type ComposerActions } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]),
    live = signal(false),
    many = signal(false);
  let actions: ComposerActions | undefined;
  keymap.bind(
    { "ctrl+3": () => actions?.setSelection?.(6), "ctrl+4": () => actions?.setSelection?.(6, 11) },
    { when: "always", overFocused: true },
  );
  return (
    <Window id="main" title="Live dictation">
      <View class="p-4 gap-4">
        <Button onPress={() => many.set(true)}>Long transcript</Button>
        <Composer
          actions={(next) => {
            actions = next;
          }}
          value={value()}
          onValueChange={value.set}
          onSubmit={() => value.set([])}
          voiceInput={{
            live: true,
            duration: 4,
            level: 0.6,
            get transcript() {
              return live()
                ? many()
                  ? Array.from({ length: 30 }, () => "Rename the helper").join("\n")
                  : "Rename the helper"
                : "";
            },
            get interim() {
              return live() ? "to sendFile" : "";
            },
            onStart: () => {
              live.set(true);
            },
            onFinish: () => "Rename the helper to sendFile",
            onCancel: () => live.set(false),
          }}
        />
      </View>
    </Window>
  );
});
