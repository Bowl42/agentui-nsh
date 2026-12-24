// Native rich dictation uses application callbacks without microphone access.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { DictationDemo } from "../../pages/composer-dictation";
mount(() => (
  <Window id="main" title="Rich dictation">
    <View class="p-4">
      <DictationDemo rich />
    </View>
  </Window>
));
