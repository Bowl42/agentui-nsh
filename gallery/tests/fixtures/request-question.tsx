// Composes request questions with Questionnaire and immutable read-only answers.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentRequest, AgentRequestOptions, AgentRequestOption } from "agentui-nsh";
import { Text, Questionnaire, QuestionnaireItem, QuestionnaireChoices, QuestionnaireChoice, QuestionnaireNavigation } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const answer = signal("");
  return (
    <Window id="question" title="Request questions">
      <View class={rootClass}>
        <AgentRequest
          testID="question"
          title="Where should the release go?"
          description="main is protected; a PR needs one review."
          decision={answer() ? { summary: `Where should the release go? ${answer()}`, meta: "Answered" } : undefined}
        >
          <If
            when={!answer()}
            else={
              <AgentRequestOptions>
                <AgentRequestOption chosen={answer() === "Open a PR against main"}>
                  Open a PR against main
                </AgentRequestOption>
                <AgentRequestOption chosen={answer() === "Push directly"}>Push directly</AgentRequestOption>
              </AgentRequestOptions>
            }
          >
            <Questionnaire
              items={[{ name: "destination", required: true }]}
              shortcuts="numbers"
              onSubmit={(answers) =>
                answer.set(answers.destination[0] === "pr" ? "Open a PR against main" : "Push directly")
              }
            >
              <QuestionnaireItem name="destination">
                <QuestionnaireChoices label="Destination">
                  <QuestionnaireChoice testID="pr" value="pr" label="Open a PR against main" />
                  <QuestionnaireChoice value="push" label="Push directly" />
                </QuestionnaireChoices>
              </QuestionnaireItem>
              <QuestionnaireNavigation labels={{ submit: "Answer" }} />
            </Questionnaire>
          </If>
        </AgentRequest>
        <AgentRequest testID="several" title="Which checks should run?" description="Choose any.">
          <Questionnaire items={[{ name: "checks", multiple: true }]} shortcuts="numbers" onSubmit={() => {}}>
            <QuestionnaireItem name="checks">
              <QuestionnaireChoices label="Checks">
                <Each of={["Lint", "Type-check", "Story tests", "Build"]}>
                  {(label) => <QuestionnaireChoice testID={label()} value={label()} label={label()} />}
                </Each>
              </QuestionnaireChoices>
            </QuestionnaireItem>
            <QuestionnaireNavigation labels={{ submit: "Run checks" }} />
          </Questionnaire>
        </AgentRequest>
        <Text testID="answer">{answer()}</Text>
      </View>
    </Window>
  );
});
