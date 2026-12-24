// A caller-owned meter ends the toolbar by Send; an icon-led mode control has no chevron.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerModePicker, ComposerSelect, UsageMeterBreakdown, type ComposerValue } from "agentui-nsh";
mount(() => {
  const value = signal<ComposerValue>(["Check the release"]);
  const mode = signal("ask");
  const model = signal("default");
  const modes = [
    { value: "ask", label: "Ask", icon: "Shield01" as const },
    { value: "auto", label: "Auto", icon: "Shield01" as const },
  ];
  return (
    <Window id="main" title="Composer trailing">
      <View class="flex-1 p-8 justify-end">
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          renderToolbar={() => (
            <>
              <ComposerSelect
                testID="model"
                title="Model"
                items={[{ value: "default", label: "Default" }]}
                value={model()}
                onValueChange={model.set}
              />
              <ComposerModePicker testID="mode" chevron={false} modes={modes} value={mode()} onValueChange={mode.set} />
              <ComposerModePicker testID="mode-chevron" modes={modes} value={mode()} onValueChange={mode.set} />
            </>
          )}
          trailing={<UsageMeterBreakdown testID="context" label="Context" value={0.4} valueText="<1%" />}
        />
      </View>
    </Window>
  );
});
