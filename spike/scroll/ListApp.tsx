import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ListView } from "./list-view";
import { Shell, type ViewProps } from "./shell";

const View = (p: ViewProps) => <ListView {...p} mode="follow" />;

mount(() => (
  <Window id="main" title="spike: List (maintainVisibleContentPosition)">
    <Shell view={View} title="List (maintainVisibleContentPosition)" />
  </Window>
));
