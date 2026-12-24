// Dedicated window for controlled fold and Add project source plays.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarOptionsStories } from "../../pages/sidebar-options-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarOptionsStories />
  </Window>
));
