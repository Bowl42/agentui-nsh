// Gallery exercises native unified diffs, multiple file headers and unchanged metadata.
import { View, signal } from "nsh";
import { DiffBlock, parseUnifiedDiff, CopyButton } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { type Page } from "../page";
const patch = `diff --git a/src/app.ts b/src/app.ts
--- a/src/app.ts
+++ b/src/app.ts
@@ -1,2 +1,3 @@
-export const label = "draft";
+export const label = "ready";
+export const enabled = true;
 export const count = 1;
diff --git a/old.txt b/new.txt
similarity index 100%
rename from old.txt
rename to new.txt
diff --git a/image.png b/image.png
Binary files a/image.png and b/image.png differ
`;
export const page: Page = {
  id: "diff-block",
  title: "Diff block",
  group: "components",
  render: () => {
    const parsed = signal(false);
    const folded = signal(false);
    const longPatch =
      "--- a/settings.ts\n+++ b/settings.ts\n@@ -1,0 +1,22 @@\n" +
      Array.from({ length: 22 }, (_, i) => `+export const item${i + 1} = ${i + 1};`).join("\n") +
      "\n";
    return (
      <View class="gap-3">
        <Button onPress={() => parsed.set(!parsed())}>{parsed() ? "Show text" : "Show parsed"}</Button>
        <Button onPress={() => folded.set(!folded())}>Toggle line folding</Button>
        <DiffBlock
          lines={folded() ? 12 : undefined}
          diff={folded() ? longPatch : parsed() ? parseUnifiedDiff(patch).slice(0, 1) : patch}
          size={parsed() ? "sm" : "default"}
          wrap={parsed()}
          testID="diff"
          actions={
            parsed()
              ? (file) => (
                  <CopyButton
                    value={file.hunks
                      .flatMap((hunk) => hunk.lines)
                      .filter((line) => line.type !== "removed")
                      .map((line) => line.text)
                      .join("\n")}
                  />
                )
              : undefined
          }
        />
      </View>
    );
  },
};
