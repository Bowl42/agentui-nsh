// Breadcrumb story compositions use internal callbacks and decorative separators.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Breadcrumb,
  BreadcrumbList,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbPage,
  BreadcrumbSeparator,
  BreadcrumbEllipsis,
  DropdownMenu,
  DropdownMenuItem,
  IconButton,
  Text,
} from "agentui-nsh/ui";
// The links' focus, which the tests read: a class (the Rust link takes the caller's `class`).
const classes = { root: "p-4 gap-6", link: "focus-visible:opacity-75" };
mount(() => {
  const opened = signal("");
  return (
    <Window id="main" title="Breadcrumb stories" defaultSize={{ width: 700, height: 400 }}>
      <View class={classes.root}>
        {["basic", "custom", "collapsed", "dropdown"].map((kind) => (
          // agentui's `aria-label` (the TSX library's labels prop).
          <Breadcrumb testID={kind} accessibilityLabel={`${kind} breadcrumb`}>
            <BreadcrumbList>
              <BreadcrumbItem>
                <BreadcrumbLink testID={`${kind}-home`} class={classes.link} onPress={() => opened.set("Home")}>
                  Home
                </BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator>{kind === "custom" ? <Text>/</Text> : undefined}</BreadcrumbSeparator>
              {kind === "collapsed" ? (
                <>
                  <BreadcrumbItem>
                    <BreadcrumbEllipsis />
                  </BreadcrumbItem>
                  <BreadcrumbSeparator />
                </>
              ) : null}
              {kind === "dropdown" ? (
                <>
                  <BreadcrumbItem>
                    <DropdownMenu
                      trigger={
                        <IconButton
                          testID="hidden-pages"
                          label="Show hidden pages"
                          focusStyle={{ opacity: 0.75 }}
                          size="sm"
                          icon="MoreHorizontalCircle01"
                          variant="ghost"
                        />
                      }
                    >
                      <DropdownMenuItem>Workspace</DropdownMenuItem>
                      <DropdownMenuItem>Projects</DropdownMenuItem>
                      <DropdownMenuItem>Settings</DropdownMenuItem>
                    </DropdownMenu>
                  </BreadcrumbItem>
                  <BreadcrumbSeparator />
                </>
              ) : null}
              <BreadcrumbItem>
                <BreadcrumbLink testID={`${kind}-agents`} class={classes.link} onPress={() => opened.set("Agents")}>
                  Agents
                </BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator>{kind === "custom" ? <Text>/</Text> : undefined}</BreadcrumbSeparator>
              <BreadcrumbItem>
                <BreadcrumbPage testID={`${kind}-current`}>acme</BreadcrumbPage>
              </BreadcrumbItem>
            </BreadcrumbList>
          </Breadcrumb>
        ))}
        <Text>Opened: {opened()}</Text>
      </View>
    </Window>
  );
});
