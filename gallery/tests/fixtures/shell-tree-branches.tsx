// Native window for the source tree connector and disclosure behavior.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellTreeBranches } from "../../pages/shell-tree-branches";
mount(() => (
  <Window id="main" defaultSize={{ width: 1100, height: 800 }}>
    <ShellTreeBranches />
  </Window>
));
