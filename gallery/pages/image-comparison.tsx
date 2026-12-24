// Source comparison states use local geometric images with theme colors, never network fixtures.
import { View, signal, token } from "nsh";
import { ImageComparison } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
export function comparisonPicture(width: number, height: number, after = false) {
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="100%" height="100%" fill="${token("muted")}"/><circle cx="${after ? "65%" : "40%"}" cy="50%" r="20%" fill="${token("muted-foreground")}"/></svg>`)}`;
}
const classes = {
  root: "gap-3",
  controls: "flex-row gap-2",
  frame: "h-80 border border-border rounded-(--radius-lg) overflow-hidden",
};
export const page: Page = {
  id: "image-comparison",
  title: "Image comparison",
  group: "components",
  render: () => <ComparisonDemo />,
};
function ComparisonDemo() {
  const shape = signal(false),
    controlled = signal(false),
    requested = signal(50);
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Button variant="outline" onPress={() => shape.set(!shape())}>
          Different shapes
        </Button>
        <Button variant="outline" onPress={() => controlled.set(!controlled())}>
          Controlled labels
        </Button>
      </View>
      <View class={classes.frame}>
        <ImageComparison
          before={{ src: comparisonPicture(1600, 900), alt: "The page before" }}
          after={{ src: comparisonPicture(shape() ? 600 : 1600, 900, true), alt: "The page after" }}
          position={controlled() ? 30 : undefined}
          labels={
            controlled()
              ? {
                  before: "Original",
                  after: "Edited",
                  divider: "Comparison position",
                  position: (n) => `${n} percent`,
                }
              : undefined
          }
          onPositionChange={requested.set}
        />
      </View>
      <Text>{`Requested position: ${Math.round(requested())}`}</Text>
    </View>
  );
}
