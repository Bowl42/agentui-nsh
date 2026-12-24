import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { playbackSource } from "./playback-source";

const image = "data:image/svg+xml," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" opacity="0.5"/></svg>');
mount(() => (
  <Window id="main" title="Translucency">
    <View class="flex-1">
      <View class="h-64"><MediaViewer name="sample.svg" src={image} alt="Sample" /></View>
      <View class="h-64"><MediaViewer name="sample.wav" kind="audio" src={playbackSource} duration={25}
        labels={{ speed: (rate: number) => `Rate ${rate}` }} /></View>
    </View>
  </Window>
));
