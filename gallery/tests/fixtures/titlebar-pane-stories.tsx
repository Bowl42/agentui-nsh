// Window-owned titlebar above the docked pane.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { TitlebarPaneStories } from "../../pages/titlebar-pane-stories";
mount(() => (
  <Window titleBar={{ style: "hidden" }} id="main" defaultSize={{ width: 1280, height: 800 }}>
    <TitlebarPaneStories />
  </Window>
));
