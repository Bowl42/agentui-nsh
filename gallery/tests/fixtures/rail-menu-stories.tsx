// Native window for sidebar-hosted area sizing.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { RailMenuStories } from "../../pages/rail-menu-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1100, height: 800 }}>
    <RailMenuStories />
  </Window>
));
