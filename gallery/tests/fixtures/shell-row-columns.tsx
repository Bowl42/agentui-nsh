// Mixed column fixture keeps native mouse geometry in a stable window.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellRowColumns } from "../../pages/shell-row-columns";
mount(() => (
  <Window id="main" defaultSize={{ width: 1200, height: 800 }}>
    <ShellRowColumns />
  </Window>
));
