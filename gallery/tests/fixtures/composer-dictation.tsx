// Uses supplied transcript callbacks, never a device microphone.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { DictationDemo } from "../../pages/composer-dictation";
mount(() => (
  <Window id="main" title="Dictation">
    <View class="p-4">
      <DictationDemo />
    </View>
  </Window>
));
