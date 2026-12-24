// Shows the source skeleton layouts beside the real controls whose space they reserve.
import { View } from "nsh";
import { ConversationSkeleton, SkeletonLines, ItemSkeleton, FieldSkeleton, UserMessage, UserMessageText } from "agentui-nsh";
import { Item, ItemContent, ItemTitle, ItemDescription, ItemMedia, type ItemSize, Field, FieldLabel, FieldDescription, FieldContent, Input, Switch, Icon } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
const classes = {
  stack: "gap-4",
  pair: "flex-row items-start gap-4",
  column: "flex-1 min-w-0",
  image: "size-full bg-muted",
  input: "w-48",
  status: "gap-4",
};
const sizes: ItemSize[] = ["default", "sm", "xs", "compact"];
export function SkeletonItems() {
  return (
    <View class={classes.stack}>
      <Each of={sizes}>
        {(size) => (
          <View class={classes.pair}>
            <View testID={`real:${size()}`} class={classes.column}>
              <Item size={size()} variant="outline">
                <ItemMedia variant="icon">
                  <Icon name="Folder01" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle>acme</ItemTitle>
                  <ItemDescription>~/code/app</ItemDescription>
                </ItemContent>
              </Item>
            </View>
            <View class={classes.column}>
              <ItemSkeleton
                testID={`placeholder:${size()}`}
                size={size()}
                variant="outline"
                media="icon"
                description={["w-3/5"]}
              />
            </View>
          </View>
        )}
      </Each>
      <View class={classes.pair}>
        <View testID="real:image" class={classes.column}>
          <Item variant="outline">
            <ItemMedia variant="image">
              <View class={classes.image} />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>diagram.png</ItemTitle>
              <ItemDescription>{"First build step.\nLast build step."}</ItemDescription>
            </ItemContent>
          </Item>
        </View>
        <View class={classes.column}>
          <ItemSkeleton testID="placeholder:image" variant="outline" media="image" description={["w-full", "w-2/3"]} />
        </View>
      </View>
      <View class={classes.pair}>
        <View testID="real:title" class={classes.column}>
          <Item variant="outline">
            <ItemContent>
              <ItemTitle>Only a title</ItemTitle>
            </ItemContent>
          </Item>
        </View>
        <View class={classes.column}>
          <ItemSkeleton testID="placeholder:title" variant="outline" />
        </View>
      </View>
      <View
        role="group"
        accessibilityLiveRegion="polite"
        accessibilityLabel="Loading projects"
        accessibilityState={{ busy: true }}
        class={classes.status}
      >
        <ItemSkeleton media="icon" description={["w-1/2"]} />
        <ItemSkeleton media="icon" description={["w-2/5"]} />
        <ItemSkeleton media="icon" description={["w-3/5"]} />
      </View>
    </View>
  );
}
export function SkeletonFields() {
  return (
    <View class={classes.stack}>
      <View class={classes.pair}>
        <View testID="real:name" class={classes.column}>
          <Field>
            <FieldLabel>Name</FieldLabel>
            <Input defaultValue="acme" />
          </Field>
        </View>
        <View class={classes.column}>
          <FieldSkeleton testID="placeholder:name" />
        </View>
      </View>
      <View class={classes.pair}>
        <View testID="real:host" class={classes.column}>
          <Field>
            <FieldLabel>Host</FieldLabel>
            <FieldDescription>Where it runs.</FieldDescription>
            <Input defaultValue="linux-box" />
          </Field>
        </View>
        <View class={classes.column}>
          <FieldSkeleton testID="placeholder:host" description="w-1/2" />
        </View>
      </View>
      <View class={classes.pair}>
        <View testID="real:sync" class={classes.column}>
          <Field orientation="horizontal">
            <FieldContent>
              <FieldLabel>Sync</FieldLabel>
              <FieldDescription>Keep it up to date.</FieldDescription>
            </FieldContent>
            <Switch />
          </Field>
        </View>
        <View class={classes.column}>
          <FieldSkeleton testID="placeholder:sync" orientation="horizontal" control="switch" description="w-3/4" />
        </View>
      </View>
      <View class={classes.pair}>
        <View testID="real:port" class={classes.column}>
          <Field orientation="horizontal">
            <FieldLabel>Port</FieldLabel>
            <Input defaultValue="8080" class={classes.input} />
          </Field>
        </View>
        <View class={classes.column}>
          <FieldSkeleton testID="placeholder:port" orientation="horizontal" />
        </View>
      </View>
    </View>
  );
}
export const page: Page = {
  id: "skeleton-layouts",
  title: "Skeleton layouts",
  group: "components",
  render: () => (
    <>
      <Section title="Conversation">
        <UserMessage>
          <UserMessageText>Make the acme build faster.</UserMessageText>
        </UserMessage>
        <ConversationSkeleton testID="layouts:conversation" />
      </Section>
      <Section title="Text lines">
        <SkeletonLines size="sm" widths={["w-1/3", "w-2/3", "w-1/2", "w-1/4"]} />
      </Section>
      <Section title="Items">
        <SkeletonItems />
      </Section>
      <Section title="Fields">
        <SkeletonFields />
      </Section>
    </>
  ),
};
