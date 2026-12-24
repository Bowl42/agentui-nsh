// Icon-only source fixture uses the native sidebar controls and hover tooltips.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarStoryDemo } from "../../pages/sidebar";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarStoryDemo icons />
  </Window>
));
