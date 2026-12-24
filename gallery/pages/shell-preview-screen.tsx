// The source Preview screen puts the native browser beside a real conversation and composer.
import { ShellThreadScreen } from "./shell-thread-screen";
import type { Page } from "../page";
export const page: Page = {
  id: "shell-preview-screen",
  title: "Preview Screen",
  group: "components",
  fill: true,
  render: () => <ShellThreadScreen preview />,
};
