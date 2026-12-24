// The actual AgentApp gallery demo, isolated for composer layout regression.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellDemo } from "../../shell-demo";
mount(() => (
  <Window id="main" defaultSize={{ width: 1100, height: 800 }}>
    <ShellDemo titlebar />
  </Window>
));
