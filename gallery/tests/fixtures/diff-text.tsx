// Diff Text story keeps distinct hunk headers, row variants, rename and binary metadata.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { DiffBlock } from "agentui-nsh";
const patch = `diff --git a/src/images.ts b/src/images.ts
--- a/src/images.ts
+++ b/src/images.ts
@@ -1,2 +1,3 @@
-old key
+new key
+save key
 unchanged
@@ -20,1 +21,1 @@
-old name
+new name
diff --git a/old.ts b/cache.ts
similarity index 100%
rename from old.ts
rename to cache.ts
diff --git a/logo.png b/logo.png
Binary files a/logo.png and b/logo.png differ
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -1,1 +1,1 @@
-old title
+new title
`;
const classes = { root: "flex-1" };
mount(() => (
  <Window id="main" title="Diff text">
    <Scroll class={classes.root}>
      <DiffBlock diff={patch} />
    </Scroll>
  </Window>
));
