// Native window fixture for rail routing and appearance stories.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { RailStories } from "../../pages/rail-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <RailStories />
  </Window>
));
