import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ListView } from "./list-view";
import { Shell, type ViewProps } from "./shell";

const View = (p: ViewProps) => <ListView {...p} mode="bottom" />;

mount(() => (
  <Window id="main" title="spike: List (alignment bottom)">
    <Shell view={View} title="List (alignment bottom)" />
  </Window>
));
