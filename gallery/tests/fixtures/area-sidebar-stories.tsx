// Native shell fixture for area sidebar callbacks and layout comparison.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { AreaSidebarStories } from "../../pages/area-sidebar-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <AreaSidebarStories />
  </Window>
));
