// Four caller-owned questions compose the native questionnaire inside a takeover card.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import {
  Composer,
  ComposerTakeover,
  AgentRequest,
  AgentRequestHeader,
  AgentRequestQuestion,
  AgentRequestOption,
  type ComposerValue,
} from "agentui-nsh";
import {
  Text,
  Questionnaire,
  QuestionnaireItem,
  QuestionnaireTitle,
  QuestionnaireChoices,
  QuestionnaireChoice,
  QuestionnaireChoiceDescription,
  QuestionnaireInput,
  QuestionnaireActions,
  QuestionnaireNavigation,
  QuestionnaireProgress,
  type QuestionnaireAnswers,
} from "agentui-nsh/ui";
const items = [
  { name: "destination", required: true },
  { name: "checks", multiple: true },
  { name: "notes" },
  { name: "when", required: true },
];
const titles = {
  destination: "Where should the release go?",
  checks: "Which checks should run before it?",
  notes: "Anything to add to the release notes?",
  when: "When should it go?",
};
mount(() => {
  const activeFocus = signal("");
  const ready = signal(false);
  const value = signal<ComposerValue>([]),
    answers = signal<QuestionnaireAnswers>({}),
    done = signal(false),
    dismissed = signal(false),
    read = signal(false);
  let target: ViewRef | undefined;
  return (
    <Window id="main" title="Several questions">
      <View class="flex-1 p-4 gap-4">
        <Text>{`Focused ${activeFocus()}`}</Text>
        <If when={ready()}>
          <Text>Questions ready</Text>
        </If>
        <If when={done() || dismissed()}>
          <AgentRequest
            title="4 questions"
            decision={{
              summary: dismissed() ? "4 questions Dismissed" : "4 questions 3 answered, 1 skipped",
              meta: dismissed() ? undefined : "By you",
            }}
            open={read()}
            onOpenChange={read.set}
          >
            <Each of={items}>
              {(item) => (
                <AgentRequestQuestion title={titles[item().name as keyof typeof titles]}>
                  <Text>{answers()[item().name]?.join(", ") || "Skipped"}</Text>
                  <If when={item().name === "checks"}>
                    <AgentRequestOption chosen={answers().checks?.includes("Lint and types")}>
                      Lint and types
                    </AgentRequestOption>
                    <AgentRequestOption chosen={answers().checks?.includes("End-to-end tests")}>
                      End-to-end tests
                    </AgentRequestOption>
                  </If>
                </AgentRequestQuestion>
              )}
            </Each>
          </AgentRequest>
        </If>
        <Text>{`${Object.values(answers()).filter((v) => v.length).length} of 4 answered · Waiting below`}</Text>
        <View class="flex-1" />
        <ComposerTakeover
          status="Questions for you"
          initialFocus={() => target}
          request={
            done() || dismissed() ? undefined : (
              // agentui's several questions: a header bar over them (its SeveralQuestions story).
              <AgentRequest
                testID="asking"
                title="The agent has 4 questions"
                header={<AgentRequestHeader icon="HelpCircle">The agent has 4 questions</AgentRequestHeader>}
                collapsible={false}
              >
                <Questionnaire
                  items={items}
                  advance
                  shortcuts="numbers"
                  onValueChange={answers.set}
                  onSubmit={(next) => {
                    answers.set(next);
                    done.set(true);
                  }}
                >
                  <View focusable ref={(r) => (target = r)} class="gap-4" onFocusIn={() => ready.set(true)}>
                    <QuestionnaireItem name="destination">
                      <QuestionnaireTitle>{titles.destination}</QuestionnaireTitle>
                      <QuestionnaireChoices label="Destination">
                        <QuestionnaireChoice testID="asking:choice" value="pr" label="Open a PR">
                          <QuestionnaireChoiceDescription>Review before release</QuestionnaireChoiceDescription>
                        </QuestionnaireChoice>
                        <QuestionnaireChoice value="branch" label="Push to a release branch" />
                      </QuestionnaireChoices>
                    </QuestionnaireItem>
                    <QuestionnaireItem name="checks">
                      <QuestionnaireTitle>{titles.checks}</QuestionnaireTitle>
                      <View onFocusIn={() => activeFocus.set("checks")} onFocusOut={() => activeFocus.set("")}>
                        <QuestionnaireChoices label="Checks">
                          <QuestionnaireChoice value="Lint and types" label="Lint and types" />
                          <QuestionnaireChoice value="Unit tests" label="Unit tests" />
                          <QuestionnaireChoice value="End-to-end tests" label="End-to-end tests" />
                        </QuestionnaireChoices>
                      </View>
                    </QuestionnaireItem>
                    <QuestionnaireItem name="notes">
                      <QuestionnaireTitle>{titles.notes}</QuestionnaireTitle>
                      <View onFocusIn={() => activeFocus.set("notes")} onFocusOut={() => activeFocus.set("")}>
                        <QuestionnaireInput label={titles.notes} />
                      </View>
                    </QuestionnaireItem>
                    <QuestionnaireItem name="when">
                      <QuestionnaireTitle>{titles.when}</QuestionnaireTitle>
                      <QuestionnaireChoices label="Timing">
                        <QuestionnaireChoice value="now" label="Now" />
                        <QuestionnaireChoice value="monday" label="On Monday morning" />
                      </QuestionnaireChoices>
                    </QuestionnaireItem>
                    <QuestionnaireActions>
                      <QuestionnaireNavigation
                        showProgress
                        labels={{ decline: "Dismiss", submit: "Answer" }}
                        onDecline={() => dismissed.set(true)}
                      />
                    </QuestionnaireActions>
                  </View>
                </Questionnaire>
              </AgentRequest>
            )
          }
        >
          <Composer value={value()} onValueChange={value.set} onSubmit={() => {}} />
        </ComposerTakeover>
      </View>
    </Window>
  );
});
