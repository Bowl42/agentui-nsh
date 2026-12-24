// Dedicated native window for app-owned pane opening and focus restoration.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { PanelFocusStories } from "../../pages/panel-focus-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <PanelFocusStories />
  </Window>
));
