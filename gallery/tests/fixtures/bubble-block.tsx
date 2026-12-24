// Block bubble surfaces preserve disclosure measurement and the existing inline text path.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Clamp } from "agentui-nsh";
import { Bubble, BubbleContent } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const sample = Array.from({ length: 10 }, (_, i) => `Sample line ${i + 1}`).join("\n");
mount(() => (
  <Window id="main" title="Block bubbles">
    <View class={rootClass}>
      <Bubble>
        <BubbleContent>Inline message</BubbleContent>
      </Bubble>
      {(["default", "secondary", "muted", "outline"] as const).map((variant) => (
        <Bubble variant={variant}>
          <BubbleContent block testID={`surface-${variant}`}>
            <Clamp lines={2} testID={`clamp-${variant}`}>
              {sample}
            </Clamp>
          </BubbleContent>
        </Bubble>
      ))}
    </View>
  </Window>
));
