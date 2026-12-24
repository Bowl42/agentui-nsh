// Places the native reader outline beside the answer in the source small desktop window.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MessageReader } from "agentui-nsh";
import { Button, IconButton } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
mount(() => {
  const visible = signal(true);
  return (
    <Window id="reader-small" title="Reader">
      <View class={rootClass}>
        <Button onPress={() => visible.set(true)}>Read answer</Button>
        <MessageReader
          testID="reader"
          open={visible()}
          onOpenChange={visible.set}
          title="Acme release notes"
          menu={<IconButton icon="MoreHorizontal" label="More" />}
        >
          {
            "## Changes\n\nThe acme cache now uses content hashes.\n\n## Breaking changes\n\nUpdate the sample configuration.\n\n## Next\n\nRun the example checks."
          }
        </MessageReader>
      </View>
    </Window>
  );
});
