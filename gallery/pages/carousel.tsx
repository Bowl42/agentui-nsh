// Exercises the carousel with agentui's variants and sample states: Previous and Next inside the
// Carousel over its sides (agentui's composition), the example inset to leave them room.
import { signal, View } from "nsh";
import { Carousel, CarouselContent, CarouselItem, CarouselPrevious, CarouselNext, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Example(props: { vertical?: boolean; multiple?: boolean; looping?: boolean }) {
  const index = signal(0);
  const plain = !props.vertical && !props.multiple && !props.looping;
  return (
    <View class={props.vertical ? "gap-2 px-12 py-12" : "gap-2 px-12"}>
      <Carousel
        orientation={props.vertical ? "vertical" : "horizontal"}
        looping={props.looping}
        index={index()}
        onChange={(e) => index.set(e.index)}
        accessibilityLabel={props.vertical ? "Vertical slides" : "Example slides"}
        class="w-80"
      >
        <CarouselContent class="h-40">
          {[1, 2, 3, 4, 5].map((n) => (
            <CarouselItem class={props.multiple ? "basis-1/2" : ""} accessibilityLabel={`Slide ${n} of 5`}>
              <View class="flex-1 items-center justify-center border border-border rounded-(--radius-lg) p-6">
                <Text size="display" weight="semibold">
                  {String(n)}
                </Text>
              </View>
            </CarouselItem>
          ))}
        </CarouselContent>
        <CarouselPrevious testID={plain ? "carousel-previous" : undefined} />
        <CarouselNext testID={plain ? "carousel-next" : undefined} />
      </Carousel>
      <Text>{`Slide ${index() + 1} of 5`}</Text>
    </View>
  );
}
export const page: Page = {
  id: "carousel",
  title: "Carousel",
  group: "ui",
  render: () => (
    <>
      <Section title="Horizontal">
        <Example />
      </Section>
      <Section title="Multiple slides">
        <Example multiple />
      </Section>
      <Section title="Vertical">
        <Example vertical />
      </Section>
      <Section title="Looping">
        <Example looping />
      </Section>
    </>
  ),
};
