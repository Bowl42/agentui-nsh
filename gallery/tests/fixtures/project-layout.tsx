// Isolated full-width project stories keep page measurements independent of gallery navigation.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ProjectLayoutStories } from "../../pages/project-layout";
mount(() => (
  <Window id="main" title="Project layout" defaultSize={{ width: 1000, height: 800 }}>
    <ProjectLayoutStories />
  </Window>
));
