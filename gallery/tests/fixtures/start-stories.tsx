// Native window fixture for the starting screen and bottom dock geometry.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { StartStories } from "../../pages/start-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <StartStories />
  </Window>
));
