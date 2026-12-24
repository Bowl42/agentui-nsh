// Isolates the native rich editor inside the composer.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerDemo } from "../../pages/composer";
mount(() => (
  <Window id="main" title="Rich composer">
    <View class="p-4">
      <ComposerDemo rich />
    </View>
  </Window>
));
