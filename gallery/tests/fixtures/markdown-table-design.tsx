// Uses synthetic short numbers and long cell text to compare agentui's unframed table design.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const laneClass = "w-96";
mount(() => (
  <Window id="main" title="Markdown table design">
    <View class={rootClass}>
      <Text size="xs" tone="muted">
        Muted reference
      </Text>
      <View class={laneClass}>
        <Markdown>
          {
            "| Chunk | Before | After |\n| :--- | ---: | ---: |\n| index.js | 412 KB | 96 KB |\n| vendor.js | 8 KB | 141 KB |\n| A longer sample description that competes for column space | 123,456,789,012.00 | 6 KB |"
          }
        </Markdown>
      </View>
    </View>
  </Window>
));
