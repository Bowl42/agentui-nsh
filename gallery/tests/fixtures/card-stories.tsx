// Card sizes and action slots retain source spacing and avoid long-title overlap.
// One string per title: a Rust part places each text run of its children in a text of its own.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Card,
  CardHeader,
  CardTitle,
  CardDescription,
  CardContent,
  CardFooter,
  CardAction,
  Button,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", card: "w-96", button: "w-full" };
mount(() => {
  const result = signal("");
  return (
    <Window id="main" title="Card stories" defaultSize={{ width: 600, height: 850 }}>
      <View class={classes.root}>
        {(["default", "sm"] as const).map((size) => (
          <View testID={`card-${size}`} class={classes.card}>
            <Card size={size}>
              <CardHeader>
                <CardTitle>{`${size} card`}</CardTitle>
                <CardDescription>{`${size} description`}</CardDescription>
              </CardHeader>
              <CardContent>
                <Text>{`${size} content`}</Text>
              </CardContent>
              <CardFooter>
                <Button
                  testID={`action-${size}`}
                  class={classes.button}
                  size={size === "sm" ? "sm" : "default"}
                  onPress={() => result.set(size)}
                >
                  Action
                </Button>
              </CardFooter>
            </Card>
          </View>
        ))}
        <View class={classes.card}>
          <Card>
            <CardHeader>
              <CardTitle>A long title for the workspace configuration card</CardTitle>
              <CardDescription>Review the configuration before continuing with this workspace.</CardDescription>
              <CardAction>
                <Button testID="details" size="sm" onPress={() => result.set("Details opened")}>
                  Details
                </Button>
              </CardAction>
            </CardHeader>
            <CardContent>
              <Text>Card with action</Text>
            </CardContent>
          </Card>
        </View>
        <Text>Result: {result()}</Text>
      </View>
    </Window>
  );
});
