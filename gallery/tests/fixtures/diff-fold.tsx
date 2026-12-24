// Source Fold/FoldEach states with two independently folded files and one short file.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { DiffBlock, type DiffFile } from "agentui-nsh";
const file = (name: string, count: number): DiffFile => ({
  name,
  oldPath: name,
  newPath: name,
  status: "modified",
  binary: false,
  added: count,
  removed: 0,
  hunks: [
    {
      header: `@@ -1,0 +1,${count} @@`,
      oldStart: 1,
      oldLines: 0,
      newStart: 1,
      newLines: count,
      lines: Array.from({ length: count }, (_, i) => ({
        type: "added",
        text: `export const item${i + 1} = ${i + 1};`,
        newLine: i + 1,
      })),
    },
  ],
});
mount(() => (
  <Window id="main" title="Diff folds">
    <View class="flex-1">
      <DiffBlock
        testID="folds"
        diff={[file("first.ts", 22), file("second.ts", 18), file("short.ts", 3)]}
        lines={12}
        labels={{ more: "Expand", less: "Reduce", lines: (n) => `(${n} rows)`, collapse: "Fold again" }}
      />
    </View>
  </Window>
));
