// Exercises the phone reader header, progress, search and heading focus.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MessageReader } from "agentui-nsh";
import { Button, IconButton } from "agentui-nsh/ui";
import { PhoneMetrics } from "./phone-metrics";
const menuClass = "size-11";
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
          actions={<PhoneMetrics />}
          menu={<IconButton class={menuClass} icon="MoreHorizontal" label="More" />}
        >
          {"## Changes\n\n" +
            "The acme cache now uses content hashes.\n\n".repeat(30) +
            "## Next\n\nRun the example checks."}
        </MessageReader>
      </View>
    </Window>
  );
});
