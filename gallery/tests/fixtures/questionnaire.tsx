// Native fixture composes agentui's questionnaire stories with observable submission and focus.
import { mount, signal, keymap, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Dialog, Text, Questionnaire, QuestionnaireItem, QuestionnaireTitle, QuestionnaireChoices, QuestionnaireChoice, QuestionnaireInput, QuestionnaireProgress, QuestionnaireError, QuestionnaireActions, QuestionnaireNavigation } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4 bg-background flex-1", tools: "flex-row gap-2", form: "w-full" };
mount(() => {
  const numbers = signal(false);
  const manual = signal(false);
  keymap.bind("ctrl+m", () => manual.set(true), { when: "always" });
  const dialog = signal(false);
  const single = signal(false);
  const result = signal("");
  const declined = signal(0);
  const focusedGroup = signal("");
  const example = () => (
    <Questionnaire
      class={classes.form}
      advance={!manual()}
      shortcuts={numbers() ? "numbers" : "letters"}
      items={
        single()
          ? [{ name: "plan", required: true }]
          : [
              { name: "direction", required: true },
              { name: "signals", multiple: true },
              { name: "timing", required: true },
            ]
      }
      onSubmit={(value) => result.set(JSON.stringify(value))}
    >
      <QuestionnaireProgress />
      <QuestionnaireItem name="direction">
        <QuestionnaireTitle>What should we prototype next?</QuestionnaireTitle>
        <QuestionnaireChoices label="Direction">
          <QuestionnaireChoice testID="delegation" value="delegation" label="Sub-agent delegation" />
          <QuestionnaireChoice testID="questions" value="questions" label="Question prompts" />
          <QuestionnaireChoice value="both" label="Both together" />
          <QuestionnaireInput testID="other" label="Another direction" placeholder="Another direction" />
        </QuestionnaireChoices>
      </QuestionnaireItem>
      <QuestionnaireItem name="signals">
        <QuestionnaireTitle>What should every progress update include?</QuestionnaireTitle>
        <View onFocusIn={() => focusedGroup.set("Signals")}>
          <QuestionnaireChoices label="Signals">
            <QuestionnaireChoice value="progress" label="Progress" />
            <QuestionnaireChoice value="decisions" label="Decisions" />
            <QuestionnaireChoice value="risks" label="Risks" />
          </QuestionnaireChoices>
        </View>
      </QuestionnaireItem>
      <QuestionnaireItem name="timing">
        <QuestionnaireTitle>When should this be revisited?</QuestionnaireTitle>
        <View onFocusIn={() => focusedGroup.set("Timing")}>
          <QuestionnaireChoices label="Timing">
            <QuestionnaireChoice value="week" label="This week" />
            <QuestionnaireChoice value="cycle" label="Next cycle" />
            <QuestionnaireChoice value="later" label="Later" />
          </QuestionnaireChoices>
        </View>
      </QuestionnaireItem>
      <QuestionnaireItem name="plan">
        <QuestionnaireTitle>Choose a plan</QuestionnaireTitle>
        <QuestionnaireChoices label="Plan">
          <QuestionnaireChoice value="plus" label="Plus" />
          <QuestionnaireChoice value="pro" label="Pro" />
          <QuestionnaireChoice value="enterprise" label="Enterprise" disabled />
        </QuestionnaireChoices>
      </QuestionnaireItem>
      <QuestionnaireError />
      <QuestionnaireActions>
        <QuestionnaireNavigation
          onDecline={() => declined.set(declined() + 1)}
          labels={{ decline: "Don't answer", submit: "Save answers" }}
        />
      </QuestionnaireActions>
    </Questionnaire>
  );
  return (
    <Window id="main" title="Questionnaire fixture" defaultSize={{ width: 640, height: 720 }}>
      <View class={classes.root}>
        <View class={classes.tools}>
          <Button onPress={() => numbers.set(true)}>Numbers</Button>
          <Button onPress={() => manual.set(true)}>Manual</Button>
          <Button onPress={() => single.set(true)}>Single</Button>
          <Button onPress={() => dialog.set(true)}>Open questionnaire</Button>
        </View>
        <If when={!dialog()}>{example()}</If>
        <If when={dialog()}>
          <Dialog title="Plan an agent interface" open onOpenChange={() => dialog.set(false)}>
            {example()}
          </Dialog>
        </If>
        <Text>{result()}</Text>
        <Text>{`Declined ${declined()}`}</Text>
        <Text>{`Focused: ${focusedGroup()}`}</Text>
      </View>
    </Window>
  );
});
