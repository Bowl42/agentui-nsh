// Tabs story fixtures keep roving focus separate from nearby menu and form actions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Tabs,
  TabsList,
  TabsTrigger,
  TabsContent,
  Input,
  Button,
  DropdownMenu,
  DropdownMenuItem,
  Icon,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-6", row: "flex-row gap-4", tabs: "w-96", input: "w-44" };
mount(() => {
  const created = signal(0);
  return (
    <Window id="main" title="Tabs stories" defaultSize={{ width: 800, height: 650 }}>
      <View class={classes.root}>
        <Tabs defaultValue="Chat" class={classes.tabs}>
          <View class={classes.row}>
            <TabsList accessibilityLabel="Main tabs">
              {["Chat", "Runs", "Tools"].map((name) => (
                <TabsTrigger testID={name} focusStyle={{ opacity: 0.75 }} value={name}>
                  {name}
                </TabsTrigger>
              ))}
            </TabsList>
            <DropdownMenu
              trigger={
                <Button testID="more" accessibilityLabel="More options" focusStyle={{ opacity: 0.75 }}>
                  More options
                </Button>
              }
            >
              <DropdownMenuItem>Settings</DropdownMenuItem>
              <DropdownMenuItem>Export</DropdownMenuItem>
              <DropdownMenuItem>Archive</DropdownMenuItem>
            </DropdownMenu>
          </View>
          {["Chat", "Runs", "Tools"].map((name) => (
            <TabsContent value={name}>
              <Text>{name} panel</Text>
            </TabsContent>
          ))}
        </Tabs>
        <Tabs defaultValue="Chat" orientation="vertical" class={classes.tabs}>
          <TabsList accessibilityLabel="Vertical tabs">
            {["Chat", "Runs", "Tools"].map((name) => (
              <TabsTrigger testID={`vertical-${name}`} value={name} focusStyle={{ opacity: 0.75 }}>
                {name}
              </TabsTrigger>
            ))}
          </TabsList>
          {["Chat", "Runs", "Tools"].map((name) => (
            <TabsContent value={name}>
              <Text>Vertical {name} panel</Text>
            </TabsContent>
          ))}
        </Tabs>
        <Tabs defaultValue="Chat">
          <TabsList accessibilityLabel="Icon tabs">
            <TabsTrigger testID="icon-chat" value="Chat" accessibilityLabel="Chat">
              <Icon name="BubbleChat" />
            </TabsTrigger>
            <TabsTrigger testID="icon-search" value="Search" accessibilityLabel="Search">
              <Icon name="Search01" />
            </TabsTrigger>
          </TabsList>
        </Tabs>
        <Tabs defaultValue="Chat">
          <View class={classes.row}>
            <TabsList accessibilityLabel="Search tabs">
              <TabsTrigger value="Chat" testID="search-chat" focusStyle={{ opacity: 0.75 }}>
                Chat
              </TabsTrigger>
              <TabsTrigger value="Runs">Runs</TabsTrigger>
            </TabsList>
            <Input
              testID="search"
              accessibilityLabel="Search chats"
              focusStyle={{ opacity: 0.75 }}
              class={classes.input}
            />
            <Button testID="new" onPress={() => created.set(created() + 1)}>
              New chat
            </Button>
          </View>
        </Tabs>
        <Text>Created: {created()}</Text>
      </View>
    </Window>
  );
});
