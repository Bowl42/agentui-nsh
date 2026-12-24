// Fictional QR payloads in several correction levels; no credentials or account links.
// Captions are elements (agentui's ReactNode): nsh's text, taking the caption's look.
import { Text } from "nsh";
import { QrCode, CopyButton } from "agentui-nsh";
import { type Page, Section, Row } from "../page";
export const page: Page = {
  id: "qr-code",
  title: "QR Code",
  group: "components",
  render: () => (
    <Section title="Locally encoded, dark on light">
      <Row>
        <QrCode value="https://example.com" caption={<Text>Scan the example</Text>} testID="qr" />
        <QrCode value="acme" size={128} level="H" label="Example code" />
        <QrCode value="https://example.com/long/example" size={192} level="L" />
      </Row>
      <CopyButton value="https://example.com" labels={{ copy: "Copy example link" }} />
      <QrCode value="https://example.com" size={128} labels={{ qrCode: "Localized code" }} caption={<Text>Scan to pair</Text>} />
    </Section>
  ),
};
