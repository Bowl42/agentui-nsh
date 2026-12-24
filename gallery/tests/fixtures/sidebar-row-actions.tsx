// Native window for row focus and pointer action layout.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarRowActionsStory } from "../../pages/sidebar-row-actions";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarRowActionsStory />
  </Window>
));
