// Displays every status shape in both palettes and the busy replacement.
import { mount, View } from "nsh";
import { Link, Button } from "nsh/base";
import { Text } from "agentui-nsh/ui";
import { Window } from "nsh/desktop";
import { StatusMark, type StatusTone } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
const rowClass = "flex-row gap-4";
const tones: StatusTone[] = ["neutral", "info", "success", "warning", "destructive"];
mount(() => (
  <Window id="status-tones" title="Status tones">
    <View class={rootClass}>
      {[false, true].map((grey) => (
        <View class={rowClass}>
          {tones.map((tone) => (
            <StatusMark
              testID={`${grey ? "grey" : "tone"}:${tone}`}
              grey={grey}
              tone={tone}
              label={`${grey ? "Grey" : "Color"} ${tone}`}
            />
          ))}
        </View>
      ))}
      <StatusMark testID="busy" busy label="Running" />
      <StatusMark testID="hover-status" tone="warning" label="Needs you" />
      <Link
        testID="status-row"
        href="https://example.com"
        openWith="app"
        onOpen={() => {}}
        accessibilityLabel="Fix the slow deploy Failed"
        focusStyle={{ opacity: 0.75 }}
      >
        <Text>Fix the slow deploy</Text>
        <StatusMark tone="destructive" label="Failed" />
      </Link>
      <Button>
        <Text>Next row</Text>
      </Button>
    </View>
  </Window>
));
