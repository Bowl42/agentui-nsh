// Native desktop capture of the touch overlay's presentation; gestures are verified separately headlessly.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerTalkOverlay } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => (
  <Window id="main" title="Held take">
    <View class="flex-1 p-4">
      <Text>Conversation</Text>
      <ComposerTalkOverlay
        top={740}
        target="send"
        starting={false}
        seconds={6}
        level={0.6}
        words="Review the example and explain the result."
        labels={{
          cancel: "Cancel",
          edit: "Edit",
          starting: "Starting…",
          releaseToSend: "Release to send",
          releaseToCancel: "Release to cancel",
          releaseToEdit: "Release to edit",
        }}
        measure={() => {}}
      />
    </View>
  </Window>
));
