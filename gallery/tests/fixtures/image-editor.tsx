// Isolated editor fixture for keyboard and pointer behavior with the gallery's local sample.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/image-editor";
mount(() => (
  <Window id="main" title="Image editor">
    <View class="flex-1 p-4">{page.render()}</View>
  </Window>
));
