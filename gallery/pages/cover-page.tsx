// Demonstrates CoverPage's fixed header/search and native scrolling body.
import { signal, View } from "nsh";
import { CoverPage } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { list: "p-4 gap-4" };
const labels = { title: "Add people", done: "Done", search: "Search people", person: (n: number) => `Teammate ${n}` };
export function CoverPageDemo() {
  const open = signal(false);
  const query = signal("");
  const names = Array.from({ length: 40 }, (_, n) => labels.person(n + 1));
  return (
    <View>
      <Button testID="cover-open" onPress={() => open.set(true)}>
        {labels.title}
      </Button>
      <CoverPage
        open={open()}
        onOpenChange={open.set}
        title={labels.title}
        action={<Button onPress={() => open.set(false)}>{labels.done}</Button>}
        search={
          <Input
            testID="people-search"
            accessibilityLabel={labels.search}
            placeholder={labels.search}
            value={query()}
            onValueChange={(event) => query.set(event.value)}
          />
        }
      >
        <View class={classes.list}>
          <Each of={names.filter((name) => name.toLowerCase().includes(query().toLowerCase()))}>
            {(name) => <Text>{name()}</Text>}
          </Each>
        </View>
      </CoverPage>
    </View>
  );
}
export const page: Page = {
  id: "cover-page",
  title: "Cover Page",
  group: "components",
  render: () => <CoverPageDemo />,
};
