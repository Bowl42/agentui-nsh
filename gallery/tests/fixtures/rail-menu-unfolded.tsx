// Narrow desktop surface follows the source unfolded viewport without claiming iOS verification.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { RailMenuStories } from "../../pages/rail-menu-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 690, height: 880 }}>
    <RailMenuStories />
  </Window>
));
