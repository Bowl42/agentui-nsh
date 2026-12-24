// The book titlebar fixture shares the integrated thread without a desktop-only window wrapper.
import { mount } from "nsh";
import { ShellThreadScreen } from "../../pages/shell-thread-screen";
mount(() => <ShellThreadScreen titlebar />);
