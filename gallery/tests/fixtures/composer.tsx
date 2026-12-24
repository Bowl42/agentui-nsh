// Isolated compact composer fixture for keyboard and layout checks.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerDemo } from "../../pages/composer";
mount(() => (
  <Window id="main" title="Composer">
    <View class="p-4">
      <ComposerDemo narrow />
    </View>
  </Window>
));
