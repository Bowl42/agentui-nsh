// Isolated native window for remote results and pagination.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ProjectPickerRemoteStory } from "../../pages/project-picker-remote";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <ProjectPickerRemoteStory />
  </Window>
));
