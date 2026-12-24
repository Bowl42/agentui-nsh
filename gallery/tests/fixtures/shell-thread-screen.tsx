// Desktop window for source Thread column and sidebar insertion geometry.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellThreadScreen } from "../../pages/shell-thread-screen";
mount(() => (
  <Window id="main" defaultSize={{ width: 1280, height: 900 }}>
    <ShellThreadScreen />
  </Window>
));
