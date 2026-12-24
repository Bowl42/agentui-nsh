// Gallery shows the native media viewer and its supported interaction states.
import { View } from "nsh";
import { MediaViewer } from "agentui-nsh";
import { type Page } from "../page";
const sample =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABgCAAAAADwESWVAAAAZklEQVR4nO3OoREAMQACwVT3/U8qeo8PmMWeYM+NfbHX/QAAAAAAAADMAe3D7AAAAAAAAAB7QPswOwAAAAAAAMAe0D7MDgAAAAAAALAHtA+zAwAAAAAAAOwB7cPsAAAAAAAAAHPAD2ZfQYcZwngGAAAAAElFTkSuQmCC";
const frame = "h-120 gap-2";
export const page: Page = {
  id: "media-viewer",
  title: "Media viewer",
  group: "components",
  render: () => {
    return (
      <View class={frame}>
        <MediaViewer
          name="Preview"
          src={sample}
          width={128}
          height={96}
          thumbnail={sample}
          placeholder={sample}
          alt="Current preview"
          transparent={false}
          when="12:04"
          versions={[{ src: sample, alt: "Original preview", when: "12:01" }]}
          onMark={() => {}}
        />
        <MediaViewer name="Unavailable image" error="The image could not be loaded." onRetry={() => {}} />
      </View>
    );
  },
};
