// Browser tab strip relocates into the native shell titlebar; its page remains in the docked pane.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellThreadScreen } from "../../pages/shell-thread-screen";
mount(() => (
  <Window id="main" defaultSize={{ width: 1280, height: 900 }}>
    <ShellThreadScreen preview titlebar />
  </Window>
));
