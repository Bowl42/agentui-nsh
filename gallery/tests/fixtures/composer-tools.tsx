// Real mode, option and effort controls in the composer's tools slot.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerToolsDemo } from "../../pages/composer";
mount(() => (
  <Window id="main" title="Composer tools">
    <View class="p-4">
      <ComposerToolsDemo />
    </View>
  </Window>
));
