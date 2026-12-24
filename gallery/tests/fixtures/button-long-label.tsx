import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "agentui-nsh/ui";
mount(() => (
  <Window id="button-long-label" title="Long button label">
    <View class="p-6 gap-4 bg-background items-start">
      <Button testID="link" variant="link" size="sm" weight="normal" class="w-56" onPress={() => {}}>
        A very long shared conversation title that will not fit in this column at all
      </Button>
      <Button testID="short" variant="outline" size="sm" onPress={() => {}}>
        Open
      </Button>
    </View>
  </Window>
));
