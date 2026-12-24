// Desktop native inline-document preview; no remote request is needed.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellThreadScreen } from "../../pages/shell-thread-screen";
mount(() => (
  <Window id="main" defaultSize={{ width: 1280, height: 900 }}>
    <ShellThreadScreen preview />
  </Window>
));
