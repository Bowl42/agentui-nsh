import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ScrollView } from "./scroll-view";
import { Shell, type ViewProps } from "./shell";

const View = (p: ViewProps) => <ScrollView {...p} strategy="layout" />;

mount(() => (
  <Window id="main" title="spike: Scroll (correct after layout)">
    <Shell view={View} title="Scroll (correct after layout)" />
  </Window>
));
