// Variable-height gallery list retained through visibility and filtering changes.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/virtual-list";
mount(() => (
  <Window id="main" title="Virtual list stories">
    <View class="flex-1 p-4">{page.render()}</View>
  </Window>
));
