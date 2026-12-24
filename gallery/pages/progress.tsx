// Exercises the progress wrapper with agentui-inspired variants and sample states.
import { signal, View } from "nsh";
import { Progress, ProgressLabel, ProgressValue, Button } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
function ProgressExamples() {
  const value = signal(50);
  return (
    <>
      <Section title="Values">
        {[0, 25, 50, 75, 100].map((value) => (
          <Progress value={value} accessibilityLabel={`Step ${value}`}>
            <ProgressLabel>{`Step ${value}`}</ProgressLabel>
            <ProgressValue />
          </Progress>
        ))}
      </Section>
      <Section title="Controlled">
        <View class="flex-row items-center gap-3">
          <Button testID="progress:decrease" variant="outline" onPress={() => value.set(Math.max(0, value() - 10))}>
            Decrease
          </Button>
          <Progress class="flex-1" testID="progress:controlled" value={value()} accessibilityLabel="Context used">
            <ProgressLabel>Context used</ProgressLabel>
            <ProgressValue />
          </Progress>
          <Button testID="progress:increase" variant="outline" onPress={() => value.set(Math.min(100, value() + 10))}>
            Increase
          </Button>
        </View>
      </Section>
      <Section title="Indeterminate">
        <Progress value={null} accessibilityLabel="Connecting">
          <ProgressLabel>Connecting</ProgressLabel>
          <ProgressValue />
        </Progress>
      </Section>
    </>
  );
}
export const page: Page = { id: "progress", title: "Progress", group: "ui", render: () => <ProgressExamples /> };
