// Native fixture for project fact rows at desktop and phone widths.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ProjectPhoneStories } from "../../pages/project-phone-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <ProjectPhoneStories />
  </Window>
));
