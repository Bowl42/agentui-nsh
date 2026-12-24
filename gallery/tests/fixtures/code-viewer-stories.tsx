// Native equivalents of CodeViewer search, JSON, labels and caller-controlled wrapping stories.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const source =
  "export function imageKey(image) {\n  if (image.content) {\n    return image.content;\n  }\n  return image.path;\n}\n";
mount(() => {
  const mode = signal("code"),
    wrap = signal(true),
    requested = signal("");
  return (
    <Window id="main" title="Code viewer stories">
      <View class="flex-1">
        <View class="flex-row gap-2">
          <Button onPress={() => mode.set("json")}>JSON sample</Button>
          <Button onPress={() => mode.set("labels")}>Custom words</Button>
          <Button onPress={() => mode.set("controlled")}>Controlled wrap</Button>
          <Button onPress={() => wrap.set(!wrap())}>External wrap</Button>
        </View>
        <CodeViewer
          // agentui reads the language from the title's extension: the JSON sample is a .json file.
          title={mode() === "json" ? "example.json" : "example.ts"}
          code={mode() === "json" ? '{"name":"acme","private":true}' : source}
          wrap={mode() === "controlled" ? wrap() : undefined}
          onWrapChange={(value) => {
            requested.set(String(value));
            if (mode() === "controlled") wrap.set(value);
          }}
          labels={
            mode() === "labels"
              ? {
                  find: "Search code",
                  findHint: "Search or :row",
                  matches: (n, total) => `${n} / ${total}`,
                  noMatches: "Nothing found",
                  line: (n) => `Row ${n}`,
                  wrap: "Wrap source",
                  copy: "Copy source",
                  copied: "Source copied",
                  previous: "Earlier",
                  next: "Later",
                  closeFind: "Dismiss search",
                }
              : undefined
          }
        />
        <Text>{`Wrap requested: ${requested()}`}</Text>
      </View>
    </Window>
  );
});
