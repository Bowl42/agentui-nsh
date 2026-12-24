// Fixture composing display wrappers for agentui behavior checks.
import { mount, View } from "nsh";
import {
  Badge,
  Bubble,
  BubbleContent,
  Item,
  ItemContent,
  ItemTitle,
  ItemLink,
  Questionnaire,
  QuestionnaireItem,
  QuestionnaireNavigation,
  QuestionnaireError,
} from "agentui-nsh/ui";
mount(() => (
  <View class="gap-4 p-4">
    <Badge onPress={() => {}} accessibilityLabel="Neutral badge">
      Neutral badge
    </Badge>
    <Bubble variant="muted">
      <BubbleContent>Conversation text</BubbleContent>
    </Bubble>
    <View testID="linked-title" class="w-48">
      <Item>
        <ItemContent>
          <ItemTitle>
            <ItemLink href="https://example.com">
              A long linked item title that should truncate without wrapping to another line
            </ItemLink>
          </ItemTitle>
        </ItemContent>
      </Item>
    </View>
    <Questionnaire
      items={[{ name: "choice", required: true }]}
      onSubmit={() => {}}
      labels={{ required: (name) => `Required: ${name}` }}
    >
      <QuestionnaireItem name="choice">
        <QuestionnaireError />
      </QuestionnaireItem>
      <QuestionnaireNavigation labels={{ submit: "Finish" }} />
    </Questionnaire>
  </View>
));
