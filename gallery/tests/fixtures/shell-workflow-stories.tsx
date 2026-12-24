// Full shell source workflows in a native desktop window.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellWorkflowStories } from "../../pages/shell-workflow-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1200, height: 900 }}>
    <ShellWorkflowStories />
  </Window>
));
