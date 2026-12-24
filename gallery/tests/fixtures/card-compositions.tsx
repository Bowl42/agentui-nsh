// Card content can reach its edges while shared spacing remains independently configurable.
import { mount, View, Image, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ScrollArea, Text, Button, ToggleGroup, ToggleGroupItem, Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter, type CardSpacing } from "agentui-nsh/ui";
// Spacing scales, edge-to-edge content and media are the TSX library's own.
const classes = {
  root: "p-6 gap-4",
  row: "flex-row items-start gap-6",
  card: "w-80",
  terms: "h-48 bg-muted/50 p-4",
  image: "w-full aspect-video",
  full: "w-full",
};
const cover =
  "data:image/svg+xml," +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 9"><rect width="16" height="9" fill="#737373"/><circle cx="8" cy="4" r="3" fill="#fafafa"/></svg>',
  );
mount(() => {
  const space = signal<CardSpacing>("default"),
    result = signal("");
  return (
    <Window id="main" title="Card compositions" defaultSize={{ width: 800, height: 850 }}>
      <View class={classes.root}>
        <ToggleGroup
          accessibilityLabel="Card spacing"
          value={[space()]}
          onValueChange={(e) => e.value.length && space.set(e.value[0] as CardSpacing)}
        >
          {(["default", "comfortable", "spacious"] as const).map((value, index) => (
            <ToggleGroupItem testID={`spacing-${index}`} value={value}>{`${[16, 24, 32][index]}px`}</ToggleGroupItem>
          ))}
        </ToggleGroup>
        <Card testID="custom" spacing={space()} class={classes.card}>
          <CardHeader>
            <CardTitle>Release health</CardTitle>
          </CardHeader>
          <CardContent>
            <Text>Checks passed</Text>
          </CardContent>
          <CardFooter>
            <Button testID="review">Review</Button>
          </CardFooter>
        </Card>
        <View class={classes.row}>
          <Card testID="terms-card" class={classes.card}>
            <CardHeader>
              <CardTitle>Terms of service</CardTitle>
              <CardDescription>Review before accepting.</CardDescription>
            </CardHeader>
            <CardContent edgeToEdge testID="edge">
              <ScrollArea
                testID="terms"
                role="region"
                accessibilityLabel="Terms"
                focusable
                focusStyle={{ opacity: 0.75 }}
                class={classes.terms}
              >
                {Array.from({ length: 12 }, (_, i) => (
                  <Text>{`Term ${i + 1}: Keep workspace access appropriate.`}</Text>
                ))}
              </ScrollArea>
            </CardContent>
            <CardFooter>
              <Button onPress={() => result.set("Accepted")}>Accept</Button>
            </CardFooter>
          </Card>
          <Card
            testID="image-card"
            class={classes.card}
            media={<Image testID="cover" src={cover} accessibilityLabel="Abstract cover" class={classes.image} />}
          >
            <CardHeader>
              <CardTitle>Research agent</CardTitle>
              <CardDescription>Summarises its findings.</CardDescription>
            </CardHeader>
            <CardFooter>
              <Button class={classes.full} onPress={() => result.set("Added")}>
                Add to workspace
              </Button>
            </CardFooter>
          </Card>
        </View>
        <Text>Result: {result()}</Text>
      </View>
    </Window>
  );
});
