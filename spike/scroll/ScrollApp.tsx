import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ScrollView } from "./scroll-view";
import { Shell, type ViewProps } from "./shell";

const View = (p: ViewProps) => <ScrollView {...p} strategy="reveal" />;

mount(() => (
  <Window id="main" title="spike: Scroll (reveal in the same turn)">
    <Shell view={View} title="Scroll (reveal in the same turn)" />
  </Window>
));
