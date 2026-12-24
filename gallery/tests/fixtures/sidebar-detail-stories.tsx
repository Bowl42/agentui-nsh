// Window for desktop and headless phone first-line geometry checks.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarDetailStories } from "../../pages/sidebar-detail-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarDetailStories />
  </Window>
));
