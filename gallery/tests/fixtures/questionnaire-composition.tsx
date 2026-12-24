// Composes Questionnaire in card slots and without descriptions, preserving source question flow.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Card, CardHeader, CardContent, CardFooter, Button, Text, Questionnaire, QuestionnaireItem, QuestionnaireTitle, QuestionnaireProgress, QuestionnaireChoices, QuestionnaireChoice, QuestionnaireNavigation } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
function App() {
  const plain = signal(false),
    answer = signal("");
  return (
    <Window id="questions" title="Questions">
      <View class={rootClass}>
        <Button onPress={() => plain.set(!plain())}>Switch composition</Button>
        <If
          when={plain()}
          else={
            <Questionnaire
              items={[
                { name: "direction", required: true },
                { name: "timing", required: true },
              ]}
              shortcuts="numbers"
              onSubmit={(a) => answer.set(JSON.stringify(a))}
            >
              <QuestionnaireItem name="direction">
                <Card>
                  <CardHeader>
                    <QuestionnaireTitle>Choose a model</QuestionnaireTitle>
                    <QuestionnaireProgress />
                  </CardHeader>
                  <CardContent>
                    <QuestionnaireChoices label="Choices">
                      <QuestionnaireChoice value="fast" label="Fast model" />
                      <QuestionnaireChoice value="large" label="Large model" />
                    </QuestionnaireChoices>
                  </CardContent>
                  <CardFooter>
                    <QuestionnaireNavigation />
                  </CardFooter>
                </Card>
              </QuestionnaireItem>
              <QuestionnaireItem name="timing">
                <Card>
                  <CardHeader>
                    <QuestionnaireTitle>When should the batch start?</QuestionnaireTitle>
                    <QuestionnaireProgress />
                  </CardHeader>
                  <CardContent>
                    <QuestionnaireChoices label="Choices">
                      <QuestionnaireChoice value="now" label="Now" />
                      <QuestionnaireChoice value="tonight" label="Tonight" />
                    </QuestionnaireChoices>
                  </CardContent>
                  <CardFooter>
                    <QuestionnaireNavigation />
                  </CardFooter>
                </Card>
              </QuestionnaireItem>
            </Questionnaire>
          }
        >
          <Questionnaire
            items={[{ name: "task", required: true }]}
            shortcuts="letters"
            onSubmit={(a) => answer.set(JSON.stringify(a))}
          >
            <QuestionnaireProgress />
            <QuestionnaireItem name="task">
              <QuestionnaireTitle>What should the agent do next?</QuestionnaireTitle>
              <QuestionnaireChoices label="Choices">
                <QuestionnaireChoice value="inspect" label="Inspect the codebase" />
                <QuestionnaireChoice value="implement" label="Implement the change" />
                <QuestionnaireChoice value="review" label="Review the result" />
              </QuestionnaireChoices>
            </QuestionnaireItem>
            <QuestionnaireNavigation />
          </Questionnaire>
        </If>
        <Text>{answer()}</Text>
      </View>
    </Window>
  );
}
mount(App);
