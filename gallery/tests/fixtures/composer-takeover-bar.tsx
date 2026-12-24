import { mount, signal, Storage } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerTakeover } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const aside = signal(false);
  return (
    <Window titleBar={{ style: "hidden" }} id="takeover-bar" title="Takeover bar" defaultSize={{ width: 800, height: 300 }}>
      <ComposerTakeover
        request={<Text>Pick a branch</Text>}
        requestId="branch"
        status="Questions for you"
        aside={aside()}
        onAsideChange={aside.set}
        onStop={() => void Storage.setItem("stopped", "yes")}
      >
        <Composer value={[]} onValueChange={() => {}} onSubmit={() => {}} />
      </ComposerTakeover>
    </Window>
  );
});
