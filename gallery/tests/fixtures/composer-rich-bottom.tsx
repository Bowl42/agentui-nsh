// Bottom-aligned compact rich input leaves room for its suggestion list above.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerDemo } from "../../pages/composer";
mount(() => (
  <Window id="main" title="Compact suggestions">
    <View class="flex-1 justify-end p-4">
      <ComposerDemo rich narrow />
    </View>
  </Window>
));
