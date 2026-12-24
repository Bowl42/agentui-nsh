// All source badge variants, spinner combinations and links use the same compact shell.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Badge, Icon, Spinner, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", row: "flex-row flex-wrap gap-2" };
const variants = [
  "default",
  "secondary",
  "destructive",
  "success",
  "warning",
  "info",
  "outline",
  "ghost",
  "link",
] as const;
mount(() => {
  const opened = signal("");
  return (
    <Window id="main" title="Badge variants" defaultSize={{ width: 800, height: 400 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          {variants.map((variant) => (
            <Badge testID={`plain-${variant}`} variant={variant}>
              {variant}
            </Badge>
          ))}
        </View>
        <View class={classes.row}>
          {variants.map((variant) => (
            <Badge testID={`busy-${variant}`} variant={variant}>
              <Spinner class="size-3" />
              {`Busy ${variant}`}
            </Badge>
          ))}
        </View>
        <View class={classes.row}>
          {(["default", "secondary", "destructive", "ghost"] as const).map((variant) => (
            <Badge
              href={`#${variant}`}
              onPress={() => opened.set(`#${variant}`)}
              testID={`link-${variant}`}
              variant={variant}
            >
              {`Open ${variant}`}
              <Icon name="ArrowUpRight01" size="xs" />
            </Badge>
          ))}
        </View>
        <Text>Opened: {opened()}</Text>
      </View>
    </Window>
  );
});
