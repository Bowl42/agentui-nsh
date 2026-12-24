// Source QR stories use locally encoded fictional payloads, explicit labels and copy feedback.
// QrCode is the Rust one (agentui's composition: the test id is its root's, the plate its image;
// a caption is an element, as agentui's ReactNode, here nsh's text taking the caption's look).
import { mount, View, Text as Words } from "nsh";
import { Window } from "nsh/desktop";
import { CopyButton, QrCode } from "agentui-nsh";
const link = `https://example.com/#pair=${"a1".repeat(32)}.${"b2".repeat(32)}.${"c3".repeat(32)}`;
const root = "p-4 gap-4 items-start",
  row = "flex-row gap-4";
mount(() => (
  <Window id="main" title="QR stories">
    <View class={root}>
      <QrCode value={link} size={240} caption={<Words>Scan to pair</Words>} testID="qr-default" />
      <CopyButton value={link} labels={{ copy: "Copy link" }} />
      <View class={row}>
        <QrCode
          value="https://example.com"
          size={128}
          level="H"
          labels={{ qrCode: "Localized code" }}
          caption={<Words>Scan this code</Words>}
          testID="qr-high"
        />
        <QrCode value="https://example.com" size={128} level="L" label="Pairing code" testID="qr-low" />
      </View>
    </View>
  </Window>
));
