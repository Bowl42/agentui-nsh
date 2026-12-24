// Many touch cards force body scrolling while the search occupies its fixed slot.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker } from "agentui-nsh";
const groups = Array.from({ length: 30 }, (_, i) => ({
  id: `group-${i}`,
  label: `Provider ${i + 1}`,
  models: [{ id: `model-${i}`, label: `Model ${i + 1}` }],
}));
mount(() => (
  <Window id="main" title="Keyboard models">
    <View class="p-4">
      <ModelPicker testID="picker" searchFrom={0} groups={groups} value="model-0" onValueChange={() => {}} />
    </View>
  </Window>
));
