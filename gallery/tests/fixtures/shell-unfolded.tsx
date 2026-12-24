// Unfolded native viewport retains the area rail beside compact navigation.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { RailStories } from "../../pages/rail-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 690, height: 880 }}>
    <RailStories />
  </Window>
));
