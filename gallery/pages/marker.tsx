// Exercises the marker wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { Marker, MarkerContent, MarkerIcon, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "marker",
  title: "Marker",
  group: "ui",
  render: () => {
    const count = signal(0);
    return (
      <>
        <Section title="Variants">
          {(["default", "border", "separator"] as const).map((variant) => (
            <Marker variant={variant}>
              <MarkerIcon name="File01" />
              <MarkerContent>Reviewed example.txt</MarkerContent>
            </Marker>
          ))}
        </Section>
        <Section title="Action">
          <Marker label="Show activity" testID="marker-action" onPress={() => count.set(count() + 1)}>
            <MarkerIcon name="ArrowRight01" />
            <MarkerContent>Show activity</MarkerContent>
          </Marker>
          <Text>{`Opened ${count()} times`}</Text>
        </Section>
      </>
    );
  },
};
