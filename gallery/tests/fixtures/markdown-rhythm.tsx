// Measures agentui paragraph, heading and list rhythm through native Markdown blocks.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="rhythm" title="Markdown rhythm">
    <View class={rootClass}>
      <Markdown testID="rhythm">
        {
          "The deploy is slower since Tuesday.\n\nIt waits on the cache.\n\n## Cause\n\n### Detail\n\nThe `build` step runs twice:\n\n- once for the app\n- once for the worker\n\n| Step | Time |\n| ---- | ---- |\n| build | 2m |"
        }
      </Markdown>
    </View>
  </Window>
));
