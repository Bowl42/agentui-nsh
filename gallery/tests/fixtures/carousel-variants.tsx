// Native carousel sizes and axes preserve source slide geometry and arrow navigation.
// agentui's composition: Previous and Next inside the Carousel, placed over its sides (or above
// and below a vertical one), the carousel inset to leave them room; `orientation` for the axis.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Carousel, CarouselContent, CarouselItem, CarouselPrevious, CarouselNext, Text } from "agentui-nsh/ui";
const classes = {
  root: "p-6 gap-6",
  example: "gap-2 px-12",
  vertical: "gap-2 px-12 py-12",
  carousel: "w-96 focus-visible:opacity-75",
  content: "h-48",
  half: "basis-1/2",
  third: "basis-1/3",
};
function Example(props: { id: string; vertical?: boolean; third?: boolean }) {
  const index = signal(0);
  return (
    <View class={props.vertical ? classes.vertical : classes.example}>
      <Carousel
        testID={props.id}
        orientation={props.vertical ? "vertical" : "horizontal"}
        class={classes.carousel}
        index={index()}
        onChange={(e) => index.set(e.index)}
      >
        <CarouselContent testID={`${props.id}:viewport`} class={classes.content}>
          {[0, 1, 2, 3, 4].map((n) => (
            <CarouselItem testID={`${props.id}:${n}`} class={props.third ? classes.third : classes.half}>
              <Text>{`Slide ${n + 1}`}</Text>
            </CarouselItem>
          ))}
        </CarouselContent>
        <CarouselPrevious />
        <CarouselNext />
      </Carousel>
      <Text>{`${props.id}: ${index()}`}</Text>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Carousel variants" defaultSize={{ width: 700, height: 1100 }}>
    <View class={classes.root}>
      <Example id="half" />
      <Example id="third" third />
      <Example id="vertical" vertical />
    </View>
  </Window>
));
