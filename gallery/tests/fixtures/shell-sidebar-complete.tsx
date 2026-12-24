// Stable desktop viewport for the source general Sidebar play.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellSidebarComplete } from "../../pages/shell-sidebar-complete";
mount(() => (
  <Window id="main" defaultSize={{ width: 1100, height: 1000 }}>
    <ShellSidebarComplete />
  </Window>
));
