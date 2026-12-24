// Native shell story window without gallery navigation in its accessibility tree.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarStories } from "../../pages/sidebar-stories";
mount(() => (
  <Window id="main" title="Sidebar stories" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarStories />
  </Window>
));
