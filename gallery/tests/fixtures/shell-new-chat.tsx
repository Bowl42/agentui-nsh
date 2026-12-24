// Native desktop window for the integrated new-chat screen.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellNewChat } from "../../pages/shell-new-chat";
mount(() => (
  <Window id="main" defaultSize={{ width: 1100, height: 800 }}>
    <ShellNewChat />
  </Window>
));
