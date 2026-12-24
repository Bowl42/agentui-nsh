// The queue's timing is visible detail; its region keeps the concise count.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerQueue, type ComposerValue } from "agentui-nsh";
mount(() => {
  const value = signal<ComposerValue>(["And tag it once checks pass"]);
  return (
    <Window id="main" title="Running queue">
      <View class="p-4 gap-2">
        <ComposerQueue
          items={[
            { id: "one", text: "Update the changelog" },
            { id: "two", text: "Open a review" },
          ]}
          labels={{ queuedDetail: "sent when this turn ends" }}
        />
        <Composer
          status="running"
          followUps
          value={value()}
          onValueChange={value.set}
          onSubmit={() => value.set([])}
          onStop={() => {}}
        />
      </View>
    </Window>
  );
});
