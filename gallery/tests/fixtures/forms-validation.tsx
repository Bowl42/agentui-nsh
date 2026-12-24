// Regression fixture: validation changes without replacing either native input.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Input, Textarea } from "agentui-nsh/ui";
mount(() => {
  const invalid = signal(false);
  return (
    <Window id="main" title="Validation fixture" defaultSize={{ width: 640, height: 480 }}>
      <View class="gap-4 p-4">
        <View
          testID="native-state"
          accessibilityLabel="Native state probe"
          accessibilityState={{ invalid: invalid(), selected: invalid() }}
        />
        <Input
          testID="input"
          accessibilityLabel="Project"
          invalid={invalid()}
          accessibilityState={{ selected: invalid() }}
        />
        <Textarea
          testID="textarea"
          accessibilityLabel="Description"
          invalid={invalid()}
          accessibilityState={{ selected: invalid() }}
        />
        <Button testID="validate" onPress={() => invalid.set(!invalid())}>
          Toggle validation
        </Button>
      </View>
    </Window>
  );
});
