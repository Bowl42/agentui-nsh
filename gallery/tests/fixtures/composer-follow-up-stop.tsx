import { mount, signal, Storage } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerQueue } from "agentui-nsh";
mount(() => {
  const value = signal<any[]>([]);
  return (
    <Window titleBar={{ style: "hidden" }} id="follow-up-stop" title="Running queue" defaultSize={{ width: 800, height: 300 }}>
      <ComposerQueue items={[{ id: "one", text: "A queued reply." }]} onReorder={() => {}} />
      <Composer
        testID="running"
        status="running"
        followUps
        followUp="queue"
        value={value()}
        onValueChange={value.set}
        onSubmit={() => {}}
        onStop={() => void Storage.setItem("stopped", "yes")}
      />
    </Window>
  );
});
