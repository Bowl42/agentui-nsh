// Mixed source rows compare shared action/status columns in both reading directions.
import { View } from "nsh";
import { FoldProvider, AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
import type { AppSidebarProject } from "agentui/native";
import { DirectionProvider, DropdownMenuItem, type Direction } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { fill: "flex-1 min-h-0" };
// Where it runs: agentui's mark is a node; the Rust rows take an icon and its name.
const mark = () => ({ icon: "Laptop" as const, label: "Runs on this computer" });
const projects: AppSidebarProject[] = [
  {
    id: "web",
    path: "~/code/web",
    conversations: [
      {
        id: "ship",
        title: "Ship the web app",
        icon: "Folder01",
        status: "running",
        get mark() {
          return mark();
        },
        children: [
          {
            id: "tests",
            title: "Run the web tests",
            icon: "Folder01",
            status: "waiting",
            get mark() {
              return mark();
            },
          },
        ],
      },
      {
        id: "docs",
        title: "Write the docs",
        icon: "Folder01",
        detail: "linux-box",
        status: "unread",
        get mark() {
          return mark();
        },
      },
      {
        id: "plain",
        title: "Plan the release",
        icon: "Folder01",
        get mark() {
          return mark();
        },
      },
    ],
  },
  {
    id: "api",
    path: "~/code/api",
    conversations: [
      {
        id: "retry",
        title: "Fix the retry",
        status: "running",
        get mark() {
          return mark();
        },
        time: "2m",
      },
    ],
  },
  {
    id: "app",
    path: "~/code/app",
    conversations: [
      {
        id: "sync",
        title: "Review cache sync",
        icon: "Folder01",
        get mark() {
          return mark();
        },
        time: "40m",
      },
    ],
  },
];
export function ShellRowColumns(props: { direction?: Direction }) {
  return (
    <DirectionProvider direction={props.direction ?? "ltr"} class={classes.fill}>
      <FoldProvider>
        <AgentApp
          defaultSidebarWidth={380}
          sidebar={
            <AgentAppSidebar
              layout="tree"
              projects={projects}
              projectsOpen={{ api: false }}
              current={{ conversation: "plain" }}
              onNewConversation={() => {}}
              projectMenu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
              conversationMenu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
            />
          }
        >
          <AgentAppHeader title="Plan the release" />
        </AgentApp>
      </FoldProvider>
    </DirectionProvider>
  );
}
export const page: Page = {
  id: "shell-row-columns",
  title: "Sidebar Columns",
  group: "components",
  fill: true,
  render: () => <ShellRowColumns />,
};
