// Source Button keyboard, disabled, loading, size and icon stories.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Icon, IconButton, Spinner, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-2", row: "flex-row gap-2 items-start" };
const variants = ["default", "secondary", "outline", "ghost", "destructive", "link"] as const;
const sizes = ["xs", "sm", "default", "lg"] as const;
mount(() => {
  const calls = signal(0);
  return (
    <Window id="main" title="Button stories" defaultSize={{ width: 800, height: 480 }}>
      <View class={classes.root}>
        <Button testID="button" focusStyle={{ opacity: 0.75 }} onPress={() => calls.set(calls() + 1)}>
          Button
        </Button>
        <View class={classes.row}>
          <Button testID="disabled" disabled onPress={() => calls.set(calls() + 1)}>
            Disabled
          </Button>
          <Button testID="loading" disabled onPress={() => calls.set(calls() + 1)}>
            <Spinner />
            Saving
          </Button>
          <Button>
            <Icon name="Add01" />
            New chat
          </Button>
          <Button>
            Continue
            <Icon name="ArrowDown01" />
          </Button>
        </View>
        {sizes.map((size) => (
          <View class={classes.row}>
            {variants.map((variant) => (
              <Button testID={`${variant}-${size}`} size={size} variant={variant}>
                {variant}
              </Button>
            ))}
            <IconButton testID={`icon-${size}`} size={size} icon="Add01" label={`Add ${size}`} />
          </View>
        ))}
        <Text>{`Calls: ${calls()}`}</Text>
      </View>
    </Window>
  );
});
