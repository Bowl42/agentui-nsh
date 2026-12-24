// Native project fact columns resize independently of the window viewport.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ProjectFactsHideStory } from "../../pages/project-facts-hide";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <ProjectFactsHideStory />
  </Window>
));
