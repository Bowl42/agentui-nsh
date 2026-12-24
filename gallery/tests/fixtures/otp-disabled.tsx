// Disabled OTP retains its partial value and never reports completion.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { InputOTP, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
mount(() => {
  const changes = signal(0),
    completions = signal(0);
  return (
    <Window id="main" title="Disabled OTP" defaultSize={{ width: 500, height: 300 }}>
      <View class={classes.root}>
        <InputOTP
          testID="otp"
          accessibilityLabel="Verification code"
          length={6}
          value="123"
          disabled
          onChange={() => changes.set(changes() + 1)}
          onComplete={() => completions.set(completions() + 1)}
        />
        <Text>
          Changes: {changes()}, completions: {completions()}
        </Text>
      </View>
    </Window>
  );
});
