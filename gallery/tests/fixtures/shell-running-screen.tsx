// Desktop source Running screen.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellRunningScreen } from "../../pages/shell-running-screen";
mount(() => (
  <Window id="main" defaultSize={{ width: 1280, height: 900 }}>
    <ShellRunningScreen />
  </Window>
));
