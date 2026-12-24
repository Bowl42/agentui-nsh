// Change the reader's text token while the same four switches stay mounted.
import { mount, View, setTheme } from "nsh";
import { Window } from "nsh/desktop";
import { Switch, Button, Text } from "agentui-nsh/ui";
import theme from "../../theme.json";
const classes = { root: "p-6 gap-4", row: "flex-row items-center gap-4" };
mount(() => (
  <Window id="main" title="Switch reader sizes" defaultSize={{ width: 650, height: 250 }}>
    <View class={classes.root}>
      <View class={classes.row}>
        {[12, 16, 20.5714].map((size) => (
          <Button
            onPress={() =>
              setTheme({
                ...theme,
                cssVars: {
                  ...theme.cssVars,
                  theme: {
                    ...theme.cssVars.theme,
                    "text-sm": `${(14 * size) / 16}px`,
                    "leading-sm": `${(20 * size) / 16}px`,
                  },
                },
              })
            }
          >{`Reader ${size}`}</Button>
        ))}
      </View>
      <Text testID="reader">Reader text</Text>
      <View class={classes.row}>
        <Switch accessibilityLabel="Default off" />
        <Switch accessibilityLabel="Default on" checked />
        <Switch accessibilityLabel="Small off" size="sm" />
        <Switch accessibilityLabel="Small on" size="sm" checked />
      </View>
    </View>
  </Window>
));
