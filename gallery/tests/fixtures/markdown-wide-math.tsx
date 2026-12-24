// Exercises native formula overflow without allowing the answer lane to grow.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const laneClass = "w-72";
mount(() => (
  <Window id="wide-math" title="Wide formula">
    <View class={rootClass}>
      <View class={laneClass}>
        <Markdown math testID="formula-answer">
          {"$$\n" + Array.from({ length: 60 }, (_, i) => `a_{${i + 1}}`).join(" + ") + "\n$$"}
        </Markdown>
      </View>
    </View>
  </Window>
));
