// Narrow desktop titlebar leaves an inset sheet below its native system row.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellThreadScreen } from "../../pages/shell-thread-screen";
mount(() => (
  <Window id="main" defaultSize={{ width: 730, height: 720 }}>
    <ShellThreadScreen preview titlebar />
  </Window>
));
