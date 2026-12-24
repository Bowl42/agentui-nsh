// The integrated source tablet can require the desktop main width and fold navigation into its rail.
import { mount } from "nsh";
import { ShellThreadScreen } from "../../pages/shell-thread-screen";
mount(() => <ShellThreadScreen rail minTouchMainWidth={false} />);
