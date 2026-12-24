// Source markers compose native links, disclosure and a drawer without nested buttons.
// agentui's composition (Rust Marker): an Icon child in MarkerIcon, accessibilityLabel for label, a status as role group with a polite live region (nsh has no status role), the link without openWith.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  Marker,
  MarkerContent,
  MarkerIcon,
  Icon,
  Spinner,
  Text,
  Button,
  Accordion,
  AccordionItem,
  AccordionTrigger,
  AccordionContent,
  Drawer,
  DrawerHeader,
  DrawerTitle,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-96", row: "gap-3" };
mount(() => {
  const actions = signal(0),
    opened = signal(false);
  return (
    <Window id="main" title="Marker stories" defaultSize={{ width: 700, height: 650 }}>
      <View class={classes.root}>
        <Marker testID="plain">
          <MarkerContent>A default marker</MarkerContent>
        </Marker>
        <Marker href="#branch" onPress={() => {}} testID="link">
          <MarkerIcon>
            <Icon name="GitBranch" />
          </MarkerIcon>
          <MarkerContent>Marker as a link</MarkerContent>
        </Marker>
        <Marker onPress={() => actions.set(actions() + 1)} accessibilityLabel="Worked for 42s" testID="worked">
          <MarkerIcon>
            <Icon name="Clock01" />
          </MarkerIcon>
          <MarkerContent>Worked for 42s</MarkerContent>
        </Marker>
        <Marker role="group" accessibilityLiveRegion="polite" accessibilityLabel="Running the eval suite" testID="running">
          <Spinner />
          <MarkerContent>Running the eval suite</MarkerContent>
        </Marker>
        <View class={classes.row}>
          {["Switched to release-candidate", "Reviewed 8 related files", "Opened implementation notes"].map(
            (label, i) => (
              <Marker variant="border" testID={`border-${i}`}>
                <MarkerIcon>
            <Icon name="File01" />
          </MarkerIcon>
                <MarkerContent>{label}</MarkerContent>
              </Marker>
            ),
          )}
        </View>
        <Marker variant="separator" testID="separator">
          <MarkerContent>Conversation compacted</MarkerContent>
        </Marker>
        <Accordion>
          <AccordionItem value="worked">
            <AccordionTrigger testID="disclosure">
              <Marker>
                <MarkerContent>Work details</MarkerContent>
              </Marker>
            </AccordionTrigger>
            <AccordionContent>
              <Text>Listed the workspace, read three files and ran the tests.</Text>
            </AccordionContent>
          </AccordionItem>
        </Accordion>
        <Marker variant="separator">
          <Button testID="drawer-trigger" onPress={() => opened.set(true)}>
            Explored 3 files
          </Button>
        </Marker>
        {/* agentui's composition: DrawerHeader/DrawerTitle (the TSX library's title prop). */}
        <Drawer swipeDirection="right" open={opened()} onOpenChange={(e) => opened.set(e.open)}>
          <DrawerHeader>
            <DrawerTitle>File activity</DrawerTitle>
          </DrawerHeader>
          <Text>Files read while preparing the response.</Text>
          <Text>app/chat/page.tsx</Text>
          <Text>components/message.tsx</Text>
          <Text>lib/ai.ts</Text>
        </Drawer>
        <Text>Actions: {actions()}</Text>
      </View>
    </Window>
  );
});
