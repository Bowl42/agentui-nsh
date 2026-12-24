import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Chip, MediaViewer, VoiceMode, VoiceModeCaption, VoiceModeCaptions } from "agentui-nsh";
import {
  Text, Button, Avatar, AvatarBadge, AvatarGroup, AvatarGroupCount, Carousel, CarouselContent, CarouselItem, CarouselNext,
  ChartContainer, ChartLegendContent, ChartTooltipContent, Icon,
} from "agentui-nsh/ui";
import { Attachment, AttachmentMedia, AttachmentTitle } from "agentui/native";

const image = "data:image/svg+xml," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32"/></svg>');
mount(() => {
  const selected = signal(-1);
  const series = signal("calls");
  return (
  <Window id="main" title="Media parts">
    <View class="flex-1 gap-2 p-4">
      <Avatar testID="portrait" name="sam"><AvatarBadge><Icon name="Add01" testID="badge-icon" /></AvatarBadge></Avatar>
      <AvatarGroup>
        <Avatar size="sm" name="sam"><AvatarBadge><Text testID="badge-text">2</Text><Icon name="Add01" testID="hidden-icon" /></AvatarBadge></Avatar>
        <AvatarGroupCount><Icon name="Add01" testID="group-icon" /></AvatarGroupCount>
      </AvatarGroup>
      <Chip testID="chip" thumbnail={image}>Sample</Chip>
      <Attachment state="uploading" variant="tile"><AttachmentMedia variant="image" src={image} /><AttachmentTitle>Sample</AttachmentTitle></Attachment>
      <Text>{`Selected ${selected()}`}</Text>
      <View class="size-1 bg-destructive/10 dark:bg-destructive/20" testID="destructive-fill" />
      <Carousel onChange={(e) => selected.set(e.index)} class="w-64 ml-16" opts={{ startIndex: 1, loop: true }}>
        <CarouselContent class="h-12"><CarouselItem>First</CarouselItem><CarouselItem>Last</CarouselItem></CarouselContent>
        <CarouselNext testID="slide-next" size="icon-lg" variant="destructive" />
      </Carousel>
      <Button testID="change-series" onPress={() => series.set(series() === "calls" ? "jobs" : series() === "jobs" ? "bytes" : "calls")}>
        Change series
      </Button>
      <ChartContainer config={{
        calls: { label: "Calls", icon: () => <Icon name="Add01" testID="calls-icon" /> },
        jobs: { label: "Jobs", icon: () => <Icon name="Search01" testID="jobs-icon" /> },
        bytes: { label: "Bytes" },
      }} class="h-32">
        <View testID="calls-legend"><ChartLegendContent payload={[{ dataKey: "calls", name: "Requests" }]} /></View>
        <View testID="calls-tooltip"><ChartTooltipContent payload={[{ key: series(), value: 12 }]} /></View>
        <ChartTooltipContent payload={[{ key: "calls", name: "Requests", value: 12 }]}
          formatter={(value, name) => `${name} (${value})`} />
      </ChartContainer>
      <ChartContainer config={{ calls: { label: "Count" }, other: { label: "Other" } }} class="h-24">
        <ChartLegendContent testID="empty-legend" payload={[]} />
        <ChartLegendContent nameKey="channel" payload={[{ channel: "calls", payload: { channel: "other" } }, { dataKey: "other", type: "none" }]} />
        <ChartTooltipContent labelKey="channel" labelFormatter={(label) => `Total ${label}`}
          payload={[{ dataKey: "calls", channel: "calls", name: "calls", value: 7 }, { dataKey: "other", type: "none", value: 9 }]} />
        <ChartTooltipContent labelFormatter={(label) => `Series ${label}`} payload={[{ dataKey: "calls", value: 3 }]} />
      </ChartContainer>
      <View class="w-64">
        <VoiceMode variant="bar" state="listening">
          <VoiceModeCaptions testID="captions"><VoiceModeCaption testID="latest">{"word ".repeat(80)}</VoiceModeCaption></VoiceModeCaptions>
        </VoiceMode>
      </View>
      <MediaViewer name="sample.svg" src={image} alt="Sample" />
    </View>
  </Window>
  );
});
