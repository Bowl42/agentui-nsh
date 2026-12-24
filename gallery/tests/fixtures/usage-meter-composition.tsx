// Source quota chips and composer rings retain native numeric announcements inside surrounding controls.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, UsageMeter, UsageMeterBreakdown, type ComposerValue } from "agentui-nsh";
import { Badge, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]);
  return (
    <Window id="main" title="Usage composition">
      <View class="p-4 gap-4">
        <Badge variant="outline">
          <UsageMeter label="Requests today" value={82} variant="bar" valueText="82 of 100">
            <Text>82/100</Text>
          </UsageMeter>
        </Badge>
        <Badge variant="secondary">
          <UsageMeter label="Storage" value={45} valueText="4.5 of 10 GB">
            <Text>4.5 GB</Text>
          </UsageMeter>
        </Badge>
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          oneLine={false}
          tools={
            <UsageMeterBreakdown
              testID="limits"
              label="Plan limits"
              rings={[
                { label: "Week", value: 41, valueText: "41%" },
                { label: "5 hours", value: 78, valueText: "78%" },
              ]}
            />
          }
        />
      </View>
    </Window>
  );
});
