import { Image, mount, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Accordion, AccordionContent, AccordionItem, Button, ButtonLink, Card, CardAction, CardDescription, CardHeader, CardTitle, Icon, Toggle } from "agentui/native";

const leading = { name: "Bookmark02", dataIcon: "inline-start" } as const;
const trailing = { name: "Bookmark02", dataIcon: "inline-end" } as const;
const cover = "data:image/svg+xml," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16"/>');
const card = { size: "sm", firstImage: true } as const;
mount(() => (
  <Window id="main" title="Control edges" defaultSize={{ width: 480, height: 640 }}>
    <View class="p-4 gap-4">
      <View class="flex-row gap-2">
        <Button testID="marked" size="xs"><Icon {...leading} />Save</Button>
        <Button testID="plain" size="xs"><Icon name="Bookmark02" />Save</Button>
        <Toggle testID="end" size="lg">Save<Icon {...trailing} /></Toggle>
        <Toggle testID="normal" size="lg">Save<Icon name="Bookmark02" /></Toggle>
      </View>
      <Card testID="card" {...card}>
        <Image testID="cover" src={cover} class="w-full h-8" />
        <CardHeader testID="header" class="border-b">
          <CardTitle testID="title">Preview</CardTitle>
          <CardAction testID="action">Edit</CardAction>
        </CardHeader>
      </Card>
      <Card>
        <CardHeader testID="full-header" class="border-b">
          <CardTitle testID="full-title">Project</CardTitle>
          <CardDescription testID="description">Overview</CardDescription>
          <CardAction testID="full-action">Edit</CardAction>
        </CardHeader>
      </Card>
      <Accordion defaultValue={["notes"]}>
        <AccordionItem value="notes">
          <AccordionContent>
            <ButtonLink variant="link" href="https://example.com">Read more</ButtonLink>
            <Text>Notes</Text>
            <Text>Details</Text>
          </AccordionContent>
        </AccordionItem>
      </Accordion>
    </View>
  </Window>
));
