// Native editor refs expose geometry for source search, fold reveal and horizontal-wrap stories.
import { host, mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { type EditorRef } from "nsh/base";
import { CodeViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const source = `import { cache } from "./cache"

export function imageKey(image) {
  if (image.content) {
    return hash(image.content)
  }
  return image.path
}

export function clear() {
  cache.clear()
}
`;
const long = Array.from({ length: 200 }, (_, i) => (i === 150 ? "const needle = 1" : `const line${i} = ${i}`)).join(
  "\n",
);
const wide = `const long = "${"a long line ".repeat(20)}"\n`;
mount(() => {
  let editor: EditorRef | undefined;
  const mode = signal("embedded"),
    report = signal(JSON.stringify({ revision: 0 })),
    requested = signal("");
  let revision = 0;
  const presses = signal(0);
  const inspect = async () => {
    if (!editor) return;
    const [offset, first, row5, row151, folds, selections, visible] = await Promise.all([
      editor.scrollOffset(),
      editor.rangeBounds({ start: { line: 0, column: 0 }, end: { line: 0, column: 20000 } }),
      editor.rangeBounds({ start: { line: 4, column: 0 }, end: { line: 4, column: 10 } }),
      editor.rangeBounds({ start: { line: 150, column: 6 }, end: { line: 150, column: 12 } }),
      editor.folds(),
      editor.selections(),
      editor.visibleRange(),
    ]);
    report.set(JSON.stringify({ revision: ++revision, offset, first, row5, row151, folds, selections, visible }));
  };
  host.on("inspect", inspect);
  return (
    <Window id="main" title="Code geometry">
      <View class="flex-1">
        <View class="flex-row gap-2">
          <Button onPress={() => mode.set("long")}>Long file</Button>
          <Button onPress={() => mode.set("wide")}>Wide line</Button>
          <Button onPress={() => editor?.fold(2)}>Fold first</Button>
          <Button onPress={() => editor?.unfold(2)}>Unfold first</Button>
          <Button
            onPress={() => {
              editor?.setScrollOffset({ x: 500, y: 0 });
            }}
          >
            Scroll right
          </Button>
          <Button
            onPress={() => {
              presses.set(presses() + 1);
              void inspect();
            }}
          >
            Inspect
          </Button>
        </View>
        <CodeViewer
          editorRef={(ref) => {
            editor = ref;
          }}
          code={mode() === "long" ? long : mode() === "wide" ? wide : source}
          lineVariant={(line) => (line === 5 ? "added" : line === 7 ? "removed" : undefined)}
          title="images.ts"
          language="TS"
          variant="embedded"
          frame={{ name: "images.ts", path: [{ label: "src" }] }}
          onWrapChange={(value) => requested.set(String(value))}
        />
        <View testID="geometry" class="h-8" accessible accessibilityLabel={report()} />
        <View class="flex-row gap-2">
          <Text>{`Requested ${requested()}`}</Text>
          <Text>{`Inspections ${presses()}`}</Text>
        </View>
      </View>
    </Window>
  );
});
