// Compact plan windows share their four columns and retain individual reset details.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { UsageMeterList } from "agentui-nsh";
mount(() => (
  <Window id="main" title="Usage windows">
    <View class="p-4">
      <UsageMeterList
        variant="compact"
        testID="windows"
        class="w-96"
        meters={[
          { label: "5 hours", value: 94, valueText: "94%", detail: "Resets in 2h", tone: "warning" },
          { label: "Week", value: 40, valueText: "40%", detail: "Resets Monday" },
          { label: "Opus this week", value: 12, valueText: "12%" },
        ]}
      />
    </View>
  </Window>
));
