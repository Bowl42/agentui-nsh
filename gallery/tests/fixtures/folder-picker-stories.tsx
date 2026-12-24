// Mounts the gallery picker to exercise typed navigation and native modal focus.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/folder-picker";
mount(() => (
  <Window id="main" title="Folder picker stories">
    <View class="flex-1 p-4">{page.render()}</View>
  </Window>
));
