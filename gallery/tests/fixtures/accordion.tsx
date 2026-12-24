// Source Accordion keyboard, multiple expansion and initially open card stories.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Accordion,
  AccordionItem,
  AccordionTrigger,
  AccordionContent,
  Card,
  CardContent,
  Button,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
mount(() => (
  <Window id="main" title="Accordion stories" defaultSize={{ width: 640, height: 800 }}>
    <View class={classes.root}>
      <Accordion>
        <AccordionItem value="first">
          <AccordionTrigger testID="first">
            <Text>Overview</Text>
          </AccordionTrigger>
          <AccordionContent>
            <Text>Overview content</Text>
          </AccordionContent>
        </AccordionItem>
        <AccordionItem value="second">
          <AccordionTrigger testID="second">
            <Text>Details</Text>
          </AccordionTrigger>
          <AccordionContent>
            <Text>Details content</Text>
          </AccordionContent>
        </AccordionItem>
        <AccordionItem value="disabled" disabled>
          <AccordionTrigger testID="disabled">
            <Text>Unavailable</Text>
          </AccordionTrigger>
          <AccordionContent>
            <Text>Disabled content</Text>
          </AccordionContent>
        </AccordionItem>
      </Accordion>
      <Accordion multiple>
        <AccordionItem value="one">
          <AccordionTrigger testID="multi-one">
            <Text>First option</Text>
          </AccordionTrigger>
          <AccordionContent>
            <Text>First content</Text>
          </AccordionContent>
        </AccordionItem>
        <AccordionItem value="two">
          <AccordionTrigger testID="multi-two">
            <Text>Second option</Text>
          </AccordionTrigger>
          <AccordionContent>
            <Text>Second content</Text>
          </AccordionContent>
        </AccordionItem>
      </Accordion>
      <Card>
        <CardContent>
          <Accordion multiple defaultValue={["plans"]}>
            <AccordionItem value="plans">
              <AccordionTrigger testID="plans">
                <Text>Plans</Text>
              </AccordionTrigger>
              <AccordionContent>
                <Button>View plans</Button>
              </AccordionContent>
            </AccordionItem>
          </Accordion>
        </CardContent>
      </Card>
    </View>
  </Window>
));
