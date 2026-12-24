// Native window for the sidebar split gallery story.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellResize } from "../../pages/shell-resize";
mount(() => (
  <Window id="main" title="Shell resizing" defaultSize={{ width: 1200, height: 800 }}>
    <ShellResize />
  </Window>
));
