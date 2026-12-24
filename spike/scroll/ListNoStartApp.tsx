import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ListView } from "./list-view";
import { Shell, type ViewProps } from "./shell";

// Control: the List without onLoadMoreAtStart, to show what it changes.
const View = (p: ViewProps) => <ListView {...p} mode="follow" keepAtStart={false} />;

mount(() => (
  <Window id="main" title="spike: List without onLoadMoreAtStart">
    <Shell view={View} title="List without onLoadMoreAtStart" />
  </Window>
));
