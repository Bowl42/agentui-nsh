// Isolated comparison keyboard fixture, using the same gallery demo.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/image-comparison";
mount(() => (
  <Window id="main" title="Image comparison">
    <View class="flex-1 p-4">{page.render()}</View>
  </Window>
));
