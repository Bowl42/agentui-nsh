// Preserves short identifiers inside a genuinely overflowing table lane.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { TablePreview } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4",
  laneClass = "w-72";
mount(() => (
  <Window id="main" title="Narrow table">
    <View class={rootClass}>
      <View class={laneClass} testID="lane">
        <TablePreview
          testID="narrow-table"
          columns={["Region", "Deploys", "Images", "Cache", "Time", "Owner", "Note"]}
          rows={[
            ["eu-west", "12", "8", "warm", "1m", "sam", "Ready"],
            ["us-east", "10", "7", "warm", "2m", "acme", "Done"],
          ]}
        />
      </View>
    </View>
  </Window>
));
