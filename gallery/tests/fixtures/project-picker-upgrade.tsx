// Isolates source controlled, detail and required project stories in a native window.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ProjectPickerUpgradeStories } from "../../pages/project-picker";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <ProjectPickerUpgradeStories />
  </Window>
));
