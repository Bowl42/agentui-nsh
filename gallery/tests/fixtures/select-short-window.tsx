// Long labels near the bottom of a short desktop window exercise native popup constraints.
import { mount, View, setTheme } from "nsh";
import { Window } from "nsh/desktop";
import theme from "../../theme.json";
import { Select, Button } from "agentui-nsh/ui";
const classes = { root: "h-full justify-end px-28 pb-8", sizes: "absolute top-4 left-4 flex-row gap-2" };
mount(() => (
  <Window id="main" title="Short select window" defaultSize={{ width: 821, height: 400 }}>
    <View class={classes.root}>
      <View class={classes.sizes}>
        {[12, 14, 16, 18].map((size) => (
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
      <Select
        accessibilityLabel="Memory"
        defaultValue="deep"
        items={[
          { value: "first", title: "First project" },
          ...Array.from({ length: 12 }, (_, i) => ({
            value: `row-${i}`,
            title: `Project ${i}: ` + "A long descriptive project name ".repeat(4),
          })),
          { value: "deep", title: "Archive folder: /unbroken/" + "example".repeat(20) },
          { value: "last", title: "Last project" },
        ]}
      />
    </View>
  </Window>
));
