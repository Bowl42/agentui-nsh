// Exercises ready, deferred, pending and failed media without fetching external assets.
import { signal } from "nsh";
import { MediaGallery, type MediaImage } from "agentui-nsh";
import { type Page, Section } from "../page";
// A transparent sample pixel; its surface color comes from theme tokens.
const pixel =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+a7z8AAAAASUVORK5CYII=";
export const page: Page = {
  id: "media-gallery",
  title: "Media Gallery",
  group: "components",
  render: () => {
    const loaded = signal(false);
    return (
      <>
        <Section title="Images">
          <MediaGallery
            max={2}
            items={[
              { alt: "First sample", src: pixel },
              { alt: "Second sample", src: pixel },
              { alt: "Third sample", src: pixel },
            ]}
          />
        </Section>
        <Section title="Generation states">
          <MediaGallery
            layout="flow"
            items={[
              { alt: "Waiting", status: "pending", elapsed: "4s" },
              { alt: "Unavailable", status: "error" },
              {
                alt: "Deferred sample",
                src: loaded() ? pixel : undefined,
                status: loaded() ? "done" : "deferred",
                onLoadRequest: () => loaded.set(true),
              },
            ]}
          />
        </Section>
        <Section title="Audio failure and transcript">
          <MediaGallery
            items={[
              {
                kind: "audio",
                title: "Recording",
                src: "asset:/missing-audio.wav",
                duration: 65,
                transcript: "An invented transcript.",
              },
            ]}
          />
        </Section>
      </>
    );
  },
};
