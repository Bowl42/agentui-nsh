// Native window fixture for mixed time lengths and missing time values.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarStatusColumns } from "../../pages/sidebar-status-columns";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarStatusColumns />
  </Window>
));
