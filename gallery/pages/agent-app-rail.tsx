// Shell gallery uses fictional projects and caller-owned navigation.
import { ShellDemo } from "../shell-demo";
import { type Page } from "../page";
export const page: Page = {
  id: "agent-app-rail",
  title: "Agent App Rail",
  group: "components",
  render: () => <ShellDemo />,
};
