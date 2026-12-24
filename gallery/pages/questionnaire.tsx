// Exercises the questionnaire wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import {
  Questionnaire,
  QuestionnaireProgress,
  QuestionnaireItem,
  QuestionnaireTitle,
  QuestionnaireDescription,
  QuestionnaireChoices,
  QuestionnaireChoice,
  QuestionnaireInput,
  QuestionnaireError,
  QuestionnaireActions,
  QuestionnaireNavigation,
  Text,
} from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "questionnaire",
  title: "Questionnaire",
  group: "ui",
  render: () => {
    const result = signal("");
    return (
      <Section title="Required, optional and free text">
        <Questionnaire
          shortcuts="letters"
          items={[
            { name: "direction", required: true },
            { name: "features", multiple: true },
            { name: "notes", required: true },
          ]}
          onSubmit={(answers) => result.set(JSON.stringify(answers))}
        >
          <QuestionnaireProgress />
          <QuestionnaireItem name="direction">
            <QuestionnaireTitle>Which direction should acme explore?</QuestionnaireTitle>
            <QuestionnaireDescription>Choose one example.</QuestionnaireDescription>
            <QuestionnaireChoices label="Direction">
              <QuestionnaireChoice testID="choice-simple" value="simple" label="A simple prototype" />
              <QuestionnaireChoice value="detailed" label="A detailed prototype" />
              <QuestionnaireChoice value="unavailable" label="Unavailable" disabled />
              <QuestionnaireInput label="Another direction" placeholder="Another direction" />
            </QuestionnaireChoices>
          </QuestionnaireItem>
          <QuestionnaireItem name="features">
            <QuestionnaireTitle>Which features matter?</QuestionnaireTitle>
            <QuestionnaireChoices label="Features">
              <QuestionnaireChoice value="search" label="Search" />
              <QuestionnaireChoice value="history" label="History" />
            </QuestionnaireChoices>
          </QuestionnaireItem>
          <QuestionnaireItem name="notes">
            <QuestionnaireTitle>Add a short note</QuestionnaireTitle>
            <QuestionnaireInput label="Note" placeholder="Describe the example" />
          </QuestionnaireItem>
          <QuestionnaireError />
          <QuestionnaireActions>
            <QuestionnaireNavigation onDecline={() => result.set("Declined")} />
          </QuestionnaireActions>
        </Questionnaire>
        <Text>{result()}</Text>
      </Section>
    );
  },
};
