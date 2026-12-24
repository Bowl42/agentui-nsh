// Native desktop fixture switches between inset and titlebar sidebar treatments.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarAlignmentStories } from "../../pages/sidebar-alignment-stories";
mount(() => (
  <Window titleBar={{ style: "hidden" }} id="main" defaultSize={{ width: 1100, height: 800 }}>
    <SidebarAlignmentStories />
  </Window>
));
