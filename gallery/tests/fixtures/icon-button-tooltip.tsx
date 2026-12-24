// IconButton tooltip override and icon tone; sample data only.
import { mount, View } from "nsh";
import { IconButton, Tooltip } from "agentui-nsh/ui";

mount(() => (
  <View class="flex-row gap-2 p-4">
    <IconButton testID="default" icon="Copy01" label="Copy" />
    <IconButton testID="feedback" icon="Tick02" label="Copy" tooltip={<Tooltip open>Copied</Tooltip>} />
    <IconButton testID="none" icon="Copy01" label="Copy" tooltip={null} />
    <IconButton testID="failed" icon="Alert02" label="Copy" iconTone="destructive" />
  </View>
));
