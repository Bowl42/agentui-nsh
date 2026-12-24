// Isolated sidebar makes native tab order independent of the gallery navigation.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { SidebarStoryDemo } from "../../pages/sidebar";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <SidebarStoryDemo />
  </Window>
));
