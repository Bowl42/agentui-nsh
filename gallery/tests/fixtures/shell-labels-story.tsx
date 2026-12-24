// Wide desktop fixture keeps both localized native split handles visible.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellLabelsStory } from "../../pages/shell-labels-story";
mount(() => (
  <Window id="main" defaultSize={{ width: 1400, height: 800 }}>
    <ShellLabelsStory />
  </Window>
));
