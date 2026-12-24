// Exercises the card wrapper with agentui-inspired variants and sample states.
import {
  Card,
  CardHeader,
  CardTitle,
  CardDescription,
  CardContent,
  CardFooter,
  CardAction,
  Button,
  Text,
  IconButton,
} from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "card",
  title: "Card",
  group: "ui",
  render: () => (
    <>
      {(["default", "sm"] as const).map((size) => (
        <Section title={size}>
          <Card size={size} class="w-96 max-w-full">
            <CardHeader>
              <CardTitle>Project summary</CardTitle>
              <CardDescription>A general purpose content surface.</CardDescription>
              <CardAction>
                <IconButton icon="Add01" label="Add item" />
              </CardAction>
            </CardHeader>
            <CardContent>
              <Text>acme has three example files.</Text>
            </CardContent>
            <CardFooter>
              <Button variant="outline">View files</Button>
            </CardFooter>
          </Card>
        </Section>
      ))}
      {(["comfortable", "spacious"] as const).map((spacing) => (
        <Section title={`${spacing} spacing`}>
          <Card spacing={spacing} class="w-96 max-w-full">
            <CardHeader>
              <CardTitle>Release health</CardTitle>
            </CardHeader>
            <CardContent>
              <Text>Checks passed</Text>
            </CardContent>
            <CardFooter>
              <Button variant="outline">Review</Button>
            </CardFooter>
          </Card>
        </Section>
      ))}
      <Section title="Content without footer">
        <Card>
          <CardHeader>
            <CardTitle>Long content</CardTitle>
          </CardHeader>
          <CardContent>
            <Text>
              A card grows with its content. This paragraph can wrap as the window narrows or the reader increases their
              text size.
            </Text>
          </CardContent>
        </Card>
      </Section>
    </>
  ),
};
