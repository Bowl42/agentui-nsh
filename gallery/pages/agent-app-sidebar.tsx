// Shell gallery uses fictional projects and caller-owned navigation.
import { ShellDemo } from "../shell-demo";
import { type Page } from "../page";
export const page: Page = {
  id: "agent-app-sidebar",
  title: "Agent App Sidebar",
  group: "components",
  render: () => <ShellDemo tree grouped />,
};
