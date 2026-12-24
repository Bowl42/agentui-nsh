// Expanded rich writing keeps Markdown syntax and native atoms while adding source decorations.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const draft =
  "## Release notes\n\nA sample release.\n\n### Upgrade\n\n- First item\n- Second item\n\n```sh\nnpm run build\n```\nDone.";
mount(() => {
  const value = signal<ComposerValue>([draft]),
    sent = signal("");
  return (
    <Window id="main" title="Expanded Markdown">
      <View class="flex-1 p-4 gap-2">
        <Composer
          rich
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          onSubmit={(next) => sent.set(JSON.stringify(next))}
          suggestions={[{ type: "mention", id: "app", label: "app.ts", trigger: "@" }]}
        />
        <Text testID="draft">{JSON.stringify(value())}</Text>
        <Text>{`Sent: ${sent()}`}</Text>
      </View>
    </Window>
  );
});
