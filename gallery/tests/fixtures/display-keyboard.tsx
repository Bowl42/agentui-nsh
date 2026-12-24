// Source display composition keyboard stories with fictional content and independent callbacks.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Link } from "nsh/base";
import {
  Alert,
  AlertAction,
  AlertTitle,
  Button,
  Empty,
  EmptyContent,
  Input,
  Card,
  CardContent,
  Field,
  FieldLabel,
  Progress,
  ProgressValue,
  Text,
  Label,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-2", compact: "p-2" };
mount(() => {
  const result = signal("");
  const value = signal(50);
  return (
    <Window id="main" title="Display keyboard stories" defaultSize={{ width: 640, height: 900 }}>
      <View class={classes.root}>
        <Alert>
          <AlertTitle>Saved</AlertTitle>
          <AlertAction>
            <Button onPress={() => result.set("Undone")}>Undo</Button>
          </AlertAction>
        </Alert>
        <Empty class={classes.compact}>
          <EmptyContent>
            <Link href="https://example.com" openWith="app" onOpen={() => result.set("Created")}>
              <Text>Create workspace</Text>
            </Link>
            <Button onPress={() => result.set("Imported")}>Import workspace</Button>
            <Input testID="search" accessibilityLabel="Search pages" focusStyle={{ opacity: 0.75 }} />
          </EmptyContent>
        </Empty>
        <Card>
          <CardContent>
            <Field>
              <Label htmlFor="display-keyboard-email">Email</Label>
              <Input id="display-keyboard-email" testID="email" focusStyle={{ opacity: 0.75 }} />
            </Field>
          </CardContent>
        </Card>
        <Button onPress={() => value.set(value() - 10)}>Decrease</Button>
        <Button onPress={() => value.set(value() + 10)}>Increase</Button>
        <Progress value={value()} accessibilityLabel="Context used">
          <ProgressValue />
        </Progress>
        <Text>{result()}</Text>
      </View>
    </Window>
  );
});
