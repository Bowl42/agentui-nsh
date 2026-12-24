// Gallery states for markdown, using made-up sample content.
import { signal } from "nsh";
import { Markdown, CopyButton, Chip } from "agentui-nsh";
import { Button, Icon } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
const source =
  '# Sample reply\n\nA **clear answer** with *emphasis*, `inline code` and a [sample link](https://example.com).\n\n- Read the output\n- Review the changes\n\n> A quoted sample.\n\n| Name | State |\n| --- | --- |\n| acme | Ready |\n\n```ts\nconst name = "acme";\nconsole.log(name);\n```';
function Example() {
  const streamed = signal('A streaming reply.\n\n```ts\nconst sample = "acme";');
  return (
    <>
      <Section title="Supported Markdown">
        <Markdown>{source}</Markdown>
      </Section>
      <Section title="Copy Markdown source">
        <CopyButton testID="copy-markdown-source" value={source} showLabel />
      </Section>
      <Section title="Unclosed fence while streaming">
        <Markdown streaming>{streamed()}</Markdown>
        <Button variant="outline" onPress={() => streamed.set(streamed() + '\nconsole.log("sample");')}>
          Stream a line
        </Button>
      </Section>
      <Section title="Caller-supplied diagram renderer">
        <Markdown
          renderDiagram={async (_code, theme) => ({
            width: 320,
            height: 100,
            svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 100"><rect x="8" y="24" width="100" height="48" fill="${theme.background}" stroke="${theme.border}"/><path d="M108 48H208" stroke="${theme.foreground}"/><rect x="208" y="24" width="100" height="48" fill="${theme.background}" stroke="${theme.border}"/></svg>`,
          })}
        >
          {"```mermaid\nflowchart LR\n A --> B\n```"}
        </Markdown>
      </Section>
      <Section title="Link icons and chip punctuation">
        <Markdown linkIcon={() => <Icon name="Globe02" size="sm" />}>
          {"See [the guide](https://example.com/guide) or https://example.com/docs."}
        </Markdown>
        <Markdown linkIsChip={(url) => url.endsWith("spec.pdf")} renderLink={(link) => <Chip>{link.text}</Chip>}>
          {
            "Read [spec.pdf](https://example.com/spec.pdf). A [plain link](https://example.com/plain), then `inline code`, continue."
          }
        </Markdown>
      </Section>
      <Section title="Long line and plain diff">
        <Markdown>
          {"```text\n" + "sample-output ".repeat(40) + "\n```\n\n```diff\n- old sample\n+ new sample\n```"}
        </Markdown>
      </Section>
    </>
  );
}
export const page: Page = { id: "markdown", title: "Markdown", group: "components", render: () => <Example /> };
