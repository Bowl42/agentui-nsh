// Demonstrates keyed disclosure retention without prescribing durable app storage.
import { signal } from "nsh";
import { FoldProvider, useFold, useSetFold } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function FoldDemo() {
  const [open, setOpen] = useFold("example", true);
  return (
    <>
      <Button onPress={() => setOpen(!open())}>{open() ? "Close example" : "Open example"}</Button>
      <If when={open()}>
        <Text>Example content</Text>
      </If>
    </>
  );
}
function Content() {
  const mounted = signal(true);
  const setFold = useSetFold();
  return (
    <Section title="Retained reader choices">
      <Button onPress={() => mounted.set(!mounted())}>{mounted() ? "Unmount example" : "Mount example"}</Button>
      <Button onPress={() => setFold("example", true)}>Reveal example</Button>
      <If when={mounted()}>
        <FoldDemo />
      </If>
    </Section>
  );
}
export const page: Page = {
  id: "fold",
  title: "Fold",
  group: "components",
  render: () => {
    const saved = signal("No choice saved");
    return (
      <FoldProvider defaultValue={{ example: false }} onValueChange={(choices) => saved.set(JSON.stringify(choices))}>
        <Content />
        <Text>{saved()}</Text>
      </FoldProvider>
    );
  },
};
