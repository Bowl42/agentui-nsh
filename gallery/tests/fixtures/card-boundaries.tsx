// Source border separation and viewport-limited cards preserve keyboard scrolling.
import { mount, View, windowSize } from "nsh";
import { Window } from "nsh/desktop";
import { Text, Button, Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter } from "agentui-nsh/ui";
// A bordered header and a scrollable, height-limited card are the TSX library's own.
const classes = { root: "p-6 flex-row items-start gap-6", card: "w-80", body: "gap-4", button: "w-full" };
mount(() => (
  <Window id="main" title="Card boundaries" defaultSize={{ width: 800, height: 600 }}>
    <View class={classes.root}>
      <Card class={classes.card} testID="border-card">
        <CardHeader bordered testID="header">
          <CardTitle>Header with Border</CardTitle>
          <CardDescription>Both the header and footer have one.</CardDescription>
        </CardHeader>
        <CardContent testID="content">
          <Text>The borders separate the words from the header and actions.</Text>
        </CardContent>
        <CardFooter testID="footer">
          <Button variant="outline" class={classes.button}>
            Footer with Border
          </Button>
        </CardFooter>
      </Card>
      <Card
        scrollable
        label="Long request"
        testID="scroll-card"
        maxHeight={windowSize().height * 0.6}
        class={classes.card}
      >
        <CardContent class={classes.body}>
          {Array.from({ length: 30 }, (_, i) => (
            <Text>{`Request ${i + 1}: Read the files and report the result.`}</Text>
          ))}
        </CardContent>
      </Card>
    </View>
  </Window>
));
