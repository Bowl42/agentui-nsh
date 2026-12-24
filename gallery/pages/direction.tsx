// Source RTL menu and tabs stories composed from existing native controls.
import { type ViewRef } from "nsh";
import {
  DirectionProvider,
  Button,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  Tabs,
  TabsList,
  TabsTrigger,
  TabsContent,
  Text,
} from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { root: "gap-6", action: "self-start" };
export const page: Page = {
  id: "direction",
  title: "Direction",
  group: "ui",
  render: () => {
    let first: ViewRef | undefined;
    return (
      <DirectionProvider direction="rtl" class={classes.root}>
        <Section title="Menu">
          <DropdownMenu
            trigger={
              <Button testID="rtl-menu" variant="outline" class={classes.action}>
                Chat actions
              </Button>
            }
          >
            <DropdownMenuItem>Rename</DropdownMenuItem>
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>Move to</DropdownMenuSubTrigger>
              <DropdownMenuSubContent>
                <DropdownMenuItem>Research</DropdownMenuItem>
                <DropdownMenuItem>Ops</DropdownMenuItem>
              </DropdownMenuSubContent>
            </DropdownMenuSub>
            <DropdownMenuItem variant="destructive">Delete</DropdownMenuItem>
          </DropdownMenu>
        </Section>
        <Section title="Tabs">
          <Button variant="ghost" class={classes.action} onPress={() => first?.focus()}>
            Focus tabs
          </Button>
          <Tabs defaultValue="chat">
            <TabsList>
              <TabsTrigger
                ref={(ref) => {
                  first = ref;
                }}
                testID="rtl-chat"
                value="chat"
              >
                Chat
              </TabsTrigger>
              <TabsTrigger focusStyle={{ opacity: 0.75 }} testID="rtl-runs" value="runs">
                Runs
              </TabsTrigger>
              <TabsTrigger value="tools">Tools</TabsTrigger>
            </TabsList>
            <TabsContent value="chat">
              <Text>Talk to the agent.</Text>
            </TabsContent>
            <TabsContent value="runs">
              <Text>Every run.</Text>
            </TabsContent>
            <TabsContent value="tools">
              <Text>Available tools.</Text>
            </TabsContent>
          </Tabs>
        </Section>
      </DirectionProvider>
    );
  },
};
