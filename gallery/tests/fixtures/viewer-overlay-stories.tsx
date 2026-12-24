// Mounts the overlay gallery with its caller-owned composer and panel callback.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/viewer-overlay";
mount(() => (
  <Window id="main" title="Viewer overlay stories">
    <View class="flex-1 p-4">{page.render()}</View>
  </Window>
));
