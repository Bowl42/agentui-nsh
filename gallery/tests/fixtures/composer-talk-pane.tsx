// Desktop presentation of a touch take over a split window; native touch remains unverified.
import { mount, signal, View, cleanup } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerTalkOverlay } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const words = signal("Review the example.");
  const timer = setTimeout(() => words.set("Review the example. ".repeat(24)), 600);
  cleanup(() => clearTimeout(timer));
  return (
    <Window id="main" title="Held take in a pane">
      <View class="flex-1 flex-row">
        <View class="w-75 bg-muted">
          <Text>Navigation</Text>
        </View>
        <View class="flex-1">
          <Text>Conversation</Text>
        </View>
      </View>
      <ComposerTalkOverlay
        top={640}
        center={600}
        target="send"
        starting={false}
        seconds={6}
        level={0.5}
        words={words()}
        labels={{
          cancel: "Cancel",
          edit: "Edit",
          starting: "Starting",
          releaseToSend: "Release to send",
          releaseToCancel: "Release to cancel",
          releaseToEdit: "Release to edit",
        }}
        measure={() => {}}
      />
    </Window>
  );
});
