// A bare composer must not invent a hint when no placeholder was supplied.
import { mount, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
mount(() => {
  const value = signal<ComposerValue>([]);
  return (
    <Window id="main" title="Composer">
      <Composer value={value()} onValueChange={value.set} onSubmit={() => {}} />
    </Window>
  );
});
