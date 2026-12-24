// Source trace keyboard paths compose native disclosures, scrollable code and dialogs.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Link, Button as NativeButton } from "nsh/base";
import { Trace, TraceLine, TraceTitle, TraceDescription, TraceCollapsible, TraceCollapsibleTrigger, TraceCollapsibleContent, CodeBlock, Dialog, Text } from "agentui-nsh/ui";
const root = "flex-1 bg-background p-4 gap-3";
mount(() => {
  const shown = signal(false);
  return (
    <Window id="main" title="Trace keyboard">
      <View testID="background" class={root}>
        <Trace>
          <TraceLine status="running">
            <TraceTitle>Running acme test</TraceTitle>
          </TraceLine>
          <Text testID="foreground">Foreground probe</Text>
          <TraceCollapsible
            content={
              <TraceCollapsibleContent>
                <CodeBlock testID="code" showHeader={false} value="v24.18.0" />
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger testID="command" label="Ran node --version" class="w-full">
              <TraceLine class="flex-1">
                <TraceTitle>Ran node --version</TraceTitle>
                <TraceDescription testID="result">0.2s</TraceDescription>
              </TraceLine>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
          <Link testID="docs" href="https://example.com/docs" openWith="app" onOpen={() => {}}>
            <Text>Read example docs</Text>
          </Link>
          <NativeButton testID="search" onPress={() => shown.set(true)}>
            <TraceTitle>Searched example docs</TraceTitle>
          </NativeButton>
          <TraceCollapsible
            content={
              <TraceCollapsibleContent>
                <Text>command not found: acme</Text>
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger testID="failed" label="Failed command">
              <TraceTitle>Failed command</TraceTitle>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
          <TraceCollapsible
            content={
              <TraceCollapsibleContent>
                <Text testID="reasoning-body">Check the build log first.</Text>
              </TraceCollapsibleContent>
            }
          >
            <TraceCollapsibleTrigger testID="reasoning" label="Thought for 12 seconds">
              <TraceTitle>Thought for 12 seconds</TraceTitle>
            </TraceCollapsibleTrigger>
          </TraceCollapsible>
        </Trace>
        <Dialog open={shown()} title="Searched example docs" onOpenChange={(e) => shown.set(e.open)}>
          <Text>Three example results.</Text>
        </Dialog>
      </View>
    </Window>
  );
});
