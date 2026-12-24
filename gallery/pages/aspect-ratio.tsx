// Source aspect-ratio stories use a token-colored placeholder in place of the SVG photo.
import { View } from "nsh";
import { AspectRatio, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = {
  row: "flex-row gap-4 items-start flex-wrap",
  frame: "w-40",
  ratio: "bg-muted items-center justify-center rounded-(--radius-lg)",
};
export const page: Page = {
  id: "aspect-ratio",
  title: "Aspect Ratio",
  group: "ui",
  render: () => (
    <View class={classes.row}>
      <Each
        of={[
          { id: "widescreen", title: "16:9", ratio: 16 / 9 },
          { id: "ultrawide", title: "21:9", ratio: 21 / 9 },
          { id: "square", title: "1:1", ratio: 1 },
          { id: "portrait", title: "9:16", ratio: 9 / 16 },
        ]}
      >
        {(item) => (
          <View class={classes.frame}>
            <Section title={item().title}>
              <AspectRatio ratio={item().ratio} testID={item().id} class={classes.ratio}>
                <Text>{item().title}</Text>
              </AspectRatio>
            </Section>
          </View>
        )}
      </Each>
    </View>
  ),
};
