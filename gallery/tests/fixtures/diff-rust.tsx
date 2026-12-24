// agentui's DiffBlock from the crate: a diff's text, the files a reader gave, a file's actions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { DiffBlock, parseUnifiedDiff } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const patch = `diff --git a/src/app.ts b/src/app.ts
--- a/src/app.ts
+++ b/src/app.ts
@@ -1,2 +1,3 @@
-export const label = "draft";
+export const label = "ready";
+export const enabled = true;
 export const count = 1;
`;
mount(() => {
  const parsed = signal(false);
  return (
    <Window id="diff" title="Diff from Rust" defaultSize={{ width: 700, height: 600 }}>
      <View class="p-4 gap-3">
        <Button onPress={() => parsed.set(!parsed())}>Parsed</Button>
        <DiffBlock
          testID="diff"
          diff={parsed() ? parseUnifiedDiff(patch) : patch}
          actions={parsed() ? (file) => <Text>{`Open ${file.name}`}</Text> : undefined}
        />
      </View>
    </Window>
  );
});
