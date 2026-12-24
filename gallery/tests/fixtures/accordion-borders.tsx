// Source bordered accordion keeps independent panels separated by eight points.
// agentui's WithBorders story: the item's border and the trigger's and content's padding are
// classes (the TSX library's `bordered` prop is not agentui's).
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Accordion, AccordionItem, AccordionTrigger, AccordionContent, Text } from "agentui-nsh/ui";
const classes = { root: "p-6", group: "w-96 gap-2" };
mount(() => (
  <Window id="main" title="Bordered accordion" defaultSize={{ width: 600, height: 450 }}>
    <View class={classes.root}>
      <Accordion class={classes.group}>
        {["Tools", "Models", "Permissions"].map((name, i) => (
          <AccordionItem value={name} class="rounded-lg border" testID={`item-${i}`}>
            <AccordionTrigger class="px-2.5" testID={`trigger-${i}`}>
              <Text>{name}</Text>
            </AccordionTrigger>
            <AccordionContent class="px-2.5 text-muted-foreground">
              <Text>{`${name} settings are saved in the workspace.`}</Text>
            </AccordionContent>
          </AccordionItem>
        ))}
      </Accordion>
    </View>
  </Window>
));
