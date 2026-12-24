// What a gallery page is, and the pieces pages share: a titled section and a
// row of states. Pages show every variant, size and state of one component.
import { type JSX, View } from "nsh";
import { Text } from "agentui-nsh/ui";

export type Page = {
  /** Shown in the gallery's list; its testID is `page:<id>`. */
  id: string;
  title: string;
  /** "ui" (the controls), "components" (conversation, input, shell, viewers) */
  group: "ui" | "components";
  /** Page owns scrolling and fills the content viewport. */
  fill?: boolean;
  render: () => JSX.Element;
};

export function Section(props: { title: string; children: JSX.Element }) {
  return (
    <View class="gap-3">
      <Text size="2sm" tone="muted" weight="medium">
        {props.title}
      </Text>
      {props.children}
    </View>
  );
}

export function Row(props: { children: JSX.Element }) {
  return <View class="flex-row flex-wrap items-center gap-2">{props.children}</View>;
}
