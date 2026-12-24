// Minimal consumer app depending on the root package through `nsh.json`
// `"dependencies"` without any `resolve.alias` indirection.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Composer,
  ComposerEditor,
  ComposerSubmit,
  ComposerToolbar,
  Markdown,
  type ComposerPart,
} from "agentui/native";

function App() {
  const count = signal(0);
  const draft = signal<ComposerPart[]>([]);
  const lastSent = signal("No messages yet");

  return (
    <View class="flex-1 bg-background p-6 gap-4">
      <Card>
        <CardHeader>
          <CardTitle>Acme Workspace</CardTitle>
          <CardDescription>Consuming the Rust agentui crate through nsh.json dependencies.</CardDescription>
        </CardHeader>
        <CardContent class="gap-3">
          <View class="flex-row items-center gap-2">
            <Badge variant="secondary">{`Clicks: ${count()}`}</Badge>
            <Button testID="increment" onPress={() => count.set(count() + 1)}>
              Increment
            </Button>
          </View>
          <Markdown>{"Ready on `~/code/app` with **zero** theme warnings."}</Markdown>
        </CardContent>
      </Card>
      <Composer
        testID="consumer-composer"
        value={draft()}
        onValueChange={({ value }) => draft.set(value)}
        onSubmit={({ submission }) => {
          const text = submission.value
            .map((part) => part.text ?? "")
            .join("")
            .trim();
          if (text) lastSent.set(text);
          draft.set([]);
        }}
      >
        <ComposerEditor placeholder="Send a note to acme" />
        <ComposerToolbar>
          <ComposerSubmit />
        </ComposerToolbar>
      </Composer>
      <View class="px-1">
        <Badge testID="last-sent" variant="outline">
          {lastSent()}
        </Badge>
      </View>
    </View>
  );
}

mount(() => (
  <Window id="main" title="Acme Consumer">
    <App />
  </Window>
));
