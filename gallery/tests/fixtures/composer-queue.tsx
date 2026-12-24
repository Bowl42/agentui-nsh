// Isolates the queue so Tab reaches its first row after the header actions.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { QueueDemo } from "../../pages/composer-queue";
mount(() => (
  <Window id="main" title="Queue">
    <View class="p-4">
      <QueueDemo />
    </View>
  </Window>
));
