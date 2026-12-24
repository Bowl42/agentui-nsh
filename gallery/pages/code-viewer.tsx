// Gallery exercises code search, native folding, wrapping and JSON formatting.
import { View, signal } from "nsh";
import { CodeViewer } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { frame: "h-120", controls: "flex-row gap-2" };
const code = `export function label(value) {
  if (value) {
    return value;
  }
  return "acme";
}
`;
export const page: Page = {
  id: "code-viewer",
  title: "Code viewer",
  group: "components",
  render: () => {
    const json = signal(false),
      wrap = signal(false),
      custom = signal(false);
    return (
      <View class={classes.frame}>
        <View class={classes.controls}>
          <Button onPress={() => json.set(!json())}>Toggle JSON</Button>
          <Button onPress={() => wrap.set(!wrap())}>External wrap</Button>
          <Button onPress={() => custom.set(!custom())}>Custom words</Button>
        </View>
        <CodeViewer
          code={json() ? '{"name":"acme","private":true}' : code}
          title={json() ? "package.json" : "app.ts"}
          wrap={wrap()}
          onWrapChange={wrap.set}
          labels={
            custom()
              ? { find: "Search source", wrap: "Wrap source", format: "Pretty JSON", copy: "Copy source" }
              : undefined
          }
        />
      </View>
    );
  },
};
