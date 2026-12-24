// Isolated minimal conversation loop, using the real gallery page.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/conversation-loop";
mount(() => (
  <Window id="main" title="Conversation">
    <View class="flex-1 bg-background min-h-0 p-4">{page.render()}</View>
  </Window>
));
