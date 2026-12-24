// Composer-style model pills sit in a stretching column beside a full-width field trigger.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker } from "agentui-nsh";
const classes = { column: "w-100 gap-4 p-4" };
const groups = [{ id: "acme", label: "acme", models: [{ id: "small", label: "Small" }] }];
mount(() => (
  <Window id="main" defaultSize={{ width: 600, height: 400 }}>
    <View class={classes.column} testID="trigger-column">
      <ModelPicker onValueChange={() => {}} testID="small" groups={groups} value="small" />
      <ModelPicker onValueChange={() => {}} testID="stale" groups={groups} value="old" valueLabel="Previous model" />
      <ModelPicker onValueChange={() => {}} testID="empty" value={null} groups={groups} />
      <ModelPicker onValueChange={() => {}} testID="field" groups={groups} value="small" field />
    </View>
  </Window>
));
