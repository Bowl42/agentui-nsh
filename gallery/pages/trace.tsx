// Exercises native trace disclosures, running glyph shimmer, links and nested steps.
import { signal, View } from "nsh";
import { Button as BaseButton, Link } from "nsh/base";
import { Trace, TraceLine, TraceIcon, TraceTitle, TraceDescription, TraceCollapsible, TraceCollapsibleTrigger, TraceCollapsibleContent, Button, Dialog, Text, ScrollArea } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = {
  rows: "w-full max-w-112 gap-2",
  wide: "w-full",
  grow: "flex-1",
  scroll: "h-48",
  link: "rounded-(--radius-md) focus-visible:ring-3 focus-visible:ring-ring/50",
};
const reasoning = "Check the example build log first.\n\nThe example cache is empty, so the assets are rebuilt.";
function TracePage() {
  const running = signal(true);
  const dialog = signal(false);
  const visited = signal("");
  return (
    <>
      <Section title="Rows and shimmer">
        <View class={classes.rows}>
          <Trace>
            <TraceLine status="running" testID="trace:running">
              <TraceIcon name="File01" />
              <TraceTitle testID="trace:shimmer">Scanning the example application files</TraceTitle>
            </TraceLine>
            <TraceCollapsible
              content={
                <TraceCollapsibleContent>
                  <Text mono>v24.0.0</Text>
                </TraceCollapsibleContent>
              }
            >
              <TraceCollapsibleTrigger label="Ran node --version" testID="trace:command" class={classes.wide}>
                <TraceLine class={classes.grow}>
                  <TraceIcon name="CommandLine" />
                  <TraceTitle>Ran node --version</TraceTitle>
                  <TraceDescription testID="trace:result">0.2s</TraceDescription>
                </TraceLine>
              </TraceCollapsibleTrigger>
            </TraceCollapsible>
            <Link
              href="https://example.com/docs"
              openWith="app"
              onOpen={() => visited.set("Documentation")}
              class={classes.link}
            >
              <TraceLine>
                <TraceIcon name="File01" />
                <TraceTitle>Read example documentation</TraceTitle>
                <TraceIcon name="ArrowRight01" />
              </TraceLine>
            </Link>
            <BaseButton
              onPress={() => dialog.set(true)}
              accessibilityLabel="Search example documentation"
              class={classes.link}
            >
              <TraceLine>
                <TraceIcon name="Search01" />
                <TraceTitle>Search example documentation</TraceTitle>
              </TraceLine>
            </BaseButton>
          </Trace>
        </View>
        <If when={dialog()}>
          <Dialog
            title="Example search"
            description="Three example sources were used."
            onOpenChange={(e) => dialog.set(e.open)}
          >
            <Text>example.com</Text>
          </Dialog>
        </If>
      </Section>
      <Section title="Tool calls">
        <View class={classes.rows}>
          <TraceLine status="pending">
            <TraceIcon name="Search01" />
            <TraceTitle>Search the example configuration</TraceTitle>
          </TraceLine>
          <TraceCollapsible
            defaultOpen
            content={
              <TraceCollapsibleContent>
                <Text mono>Example command completed.</Text>
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger label="Completed command">
              <TraceLine>
                <TraceTitle>Completed command</TraceTitle>
              </TraceLine>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
          <TraceCollapsible
            content={
              <TraceCollapsibleContent>
                <Text mono>command not found: example-tool</Text>
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger label="Failed example command" testID="trace:failed">
              <TraceLine status="error">
                <TraceIcon name="CommandLine" />
                <TraceTitle>Failed example command</TraceTitle>
              </TraceLine>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
        </View>
      </Section>
      <Section title="Reasoning and nested steps">
        <View class={classes.rows}>
          <TraceCollapsible
            content={
              <TraceCollapsibleContent>
                <Text tone="muted">{reasoning}</Text>
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger label="Thought for 12 seconds" testID="trace:reasoning">
              <TraceTitle>Thought for 12 seconds</TraceTitle>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
          <TraceCollapsible
            defaultOpen
            content={
              <TraceCollapsibleContent>
                <TraceCollapsible
                  defaultOpen
                  content={
                    <TraceCollapsibleContent>
                      <Text tone="muted">The example cache is empty.</Text>
                    </TraceCollapsibleContent>
                  }
                >
                  <TraceCollapsibleTrigger label="Read example build log">
                    <TraceTitle>Read example build log</TraceTitle>
                  </TraceCollapsibleTrigger>
                </TraceCollapsible>
                <TraceLine status="running">
                  <TraceTitle>Searching for the example cache key</TraceTitle>
                </TraceLine>
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger label="Investigating example build">
              <TraceLine status="running">
                <TraceTitle>Investigating example build</TraceTitle>
              </TraceLine>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
        </View>
      </Section>
      <Section title="Sources">
        <TraceCollapsible
          defaultOpen
          content={
            <TraceCollapsibleContent>
              <Trace>
                {["Caching example outputs", "Example asset reference", "Example build hooks"].map((title, index) => (
                  <Link
                    href={`https://example.com/source/${index + 1}`}
                    openWith="app"
                    onOpen={() => visited.set(title)}
                    class={classes.link}
                  >
                    <TraceLine>
                      <TraceIcon name="File01" />
                      <TraceTitle>{title}</TraceTitle>
                      <TraceIcon name="ArrowRight01" />
                    </TraceLine>
                  </Link>
                ))}
              </Trace>
            </TraceCollapsibleContent>
          }
        >
          <TraceCollapsibleTrigger label="Used 3 sources">
            <TraceTitle>Used 3 sources</TraceTitle>
          </TraceCollapsibleTrigger>
        </TraceCollapsible>
        <Text>Opened {visited() || "none"}</Text>
      </Section>
      <Section title="Whole turn">
        <TraceCollapsible
          defaultOpen
          content={
            <TraceCollapsibleContent>
              <TraceLine>
                <TraceTitle>Read the example configuration</TraceTitle>
              </TraceLine>
              <TraceLine status="error">
                <TraceTitle>Failed example command</TraceTitle>
              </TraceLine>
              <Text tone="muted">Read the example documentation next.</Text>
            </TraceCollapsibleContent>
          }
        >
          <TraceCollapsibleTrigger label="Worked for 2 minutes, 1 command failed">
            <TraceLine status="error">
              <TraceTitle>Worked for 2 minutes, 1 command failed</TraceTitle>
            </TraceLine>
          </TraceCollapsibleTrigger>
        </TraceCollapsible>
      </Section>
      <Section title="Offscreen running steps">
        <Button variant="outline" onPress={() => running.set(!running())}>
          {running() ? "Stop running" : "Start running"}
        </Button>
        <ScrollArea testID="trace:scroll" accessibilityLabel="Running steps" class={classes.scroll}>
          <Trace>
            {Array.from({ length: 30 }, (_, index) => (
              <TraceLine status={running() ? "running" : "pending"} testID={`trace:step:${index + 1}`}>
                <TraceTitle>Running step {index + 1}</TraceTitle>
              </TraceLine>
            ))}
          </Trace>
        </ScrollArea>
      </Section>
    </>
  );
}
export const page: Page = { id: "trace", title: "Trace", group: "ui", render: TracePage };
