// Named quota tones, segmented breakdown and constrained long rows.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { UsageMeter, UsageMeterBreakdown, Composer, ModelPicker } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const crowded = signal(false);
  return (
    <Window id="main" title="Usage details">
      <View class="p-4 gap-4">
        <View class="flex-row gap-4">
          <UsageMeter testID="plain" label="Plain" value={50} />
          <UsageMeter testID="near" label="Near" value={85} tone="warning" valueText="85%, near the limit" />
          <UsageMeter testID="reached" label="Reached" value={100} tone="destructive" valueText="Limit reached" />
          <UsageMeter testID="near-bar" label="Near bar" value={85} variant="bar" tone="warning" />
          <UsageMeter testID="quiet" label="Plan" value={40} tone="quiet" />
          <UsageMeter testID="quiet-bar" label="Plan bar" value={40} variant="bar" tone="quiet" />
          <UsageMeter testID="at-bar" label="At" value={100} variant="bar" tone="destructive" />
        </View>
        <View testID="warning-probe" class="size-1 bg-warning" />
        <View testID="quiet-probe" class="size-1 bg-muted-foreground" />
        <View testID="destructive-probe" class="size-1 bg-destructive" />
        <Button onPress={() => crowded.set(true)}>Crowded</Button>
        <UsageMeterBreakdown
          testID="tokens"
          label="Tokens"
          value={62000}
          max={200000}
          valueText="62k of 200k"
          contentClass={crowded() ? "w-full" : undefined}
          rows={
            crowded()
              ? Array.from({ length: 60 }, (_, i) => ({ label: `Tool result ${i + 1}`, value: "1.2k" }))
              : [
                  { label: "Instructions", value: "3.1k", amount: 3100 },
                  { label: "Messages", value: "41.2k", amount: 41200 },
                  { label: "Tool results", value: "14.6k", amount: 14600 },
                  { label: "Files", value: "3.1k", amount: 3100 },
                  { label: "Free", value: "138k" },
                ]
          }
          footer={<Text>Older messages are summarised near the limit.</Text>}
        />
        <UsageMeterBreakdown
          testID="context"
          label="Context"
          value={85}
          valueText="85%"
          tone="warning"
          rows={[{ label: "Messages", value: "170k" }]}
        />
        <Composer
          value={[]}
          oneLine={false}
          onValueChange={() => {}}
          onSubmit={() => {}}
          tools={
            <>
              <ModelPicker
                value="alpha"
                groups={[{ id: "acme", label: "Acme", models: [{ id: "alpha", label: "Alpha" }] }]}
                onValueChange={() => {}}
                triggerEnd={<UsageMeter testID="plan" label="Plan usage" value={85} variant="bar" tone="warning" />}
              />
              <UsageMeterBreakdown
                testID="own"
                label="Conversation"
                value={31}
                valueText="31%"
                variant="bar"
                tone="quiet"
                graphicClass="w-6"
              />
            </>
          }
        />
      </View>
    </Window>
  );
});
