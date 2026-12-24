// Gallery shows the native pdf viewer and its supported interaction states.
import { View, signal } from "nsh";
import { PdfViewer } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
import { type Page } from "../page";
const sample =
  "data:application/pdf;base64,JVBERi0xLjQKMSAwIG9iago8PCAvVHlwZSAvQ2F0YWxvZyAvUGFnZXMgMiAwIFIgPj4KZW5kb2JqCjIgMCBvYmoKPDwgL1R5cGUgL1BhZ2VzIC9LaWRzIFszIDAgUiA0IDAgUl0gL0NvdW50IDIgPj4KZW5kb2JqCjMgMCBvYmoKPDwgL1R5cGUgL1BhZ2UgL1BhcmVudCAyIDAgUiAvTWVkaWFCb3ggWzAgMCAzMDAgNDAwXSAvUmVzb3VyY2VzIDw8IC9Gb250IDw8IC9GMSA1IDAgUiA+PiA+PiAvQ29udGVudHMgNiAwIFIgPj4KZW5kb2JqCjQgMCBvYmoKPDwgL1R5cGUgL1BhZ2UgL1BhcmVudCAyIDAgUiAvTWVkaWFCb3ggWzAgMCAzMDAgNDAwXSAvUmVzb3VyY2VzIDw8IC9Gb250IDw8IC9GMSA1IDAgUiA+PiA+PiAvQ29udGVudHMgNyAwIFIgPj4KZW5kb2JqCjUgMCBvYmoKPDwgL1R5cGUgL0ZvbnQgL1N1YnR5cGUgL1R5cGUxIC9CYXNlRm9udCAvSGVsdmV0aWNhID4+CmVuZG9iago2IDAgb2JqCjw8IC9MZW5ndGggNDggPj4Kc3RyZWFtCkJUIC9GMSAyNCBUZiA0MCAzMDAgVGQgKGFjbWUgUERGIHBhZ2Ugb25lKSBUaiBFVAplbmRzdHJlYW0KZW5kb2JqCjcgMCBvYmoKPDwgL0xlbmd0aCA0OCA+PgpzdHJlYW0KQlQgL0YxIDI0IFRmIDQwIDMwMCBUZCAoYWNtZSBQREYgcGFnZSB0d28pIFRqIEVUCmVuZHN0cmVhbQplbmRvYmoKeHJlZgowIDgKMDAwMDAwMDAwMCA2NTUzNSBmIAowMDAwMDAwMDA5IDAwMDAwIG4gCjAwMDAwMDAwNTggMDAwMDAgbiAKMDAwMDAwMDEyMSAwMDAwMCBuIAowMDAwMDAwMjQ3IDAwMDAwIG4gCjAwMDAwMDAzNzMgMDAwMDAgbiAKMDAwMDAwMDQ0MyAwMDAwMCBuIAowMDAwMDAwNTQxIDAwMDAwIG4gCnRyYWlsZXIKPDwgL1NpemUgOCAvUm9vdCAxIDAgUiA+PgpzdGFydHhyZWYKNjM5CiUlRU9G";
const frame = "h-120 gap-2";
export const page: Page = {
  id: "pdf-viewer",
  title: "PDF viewer",
  group: "components",
  render: () => {
    const loaded = signal(false);
    const rendered = signal(false);
    return (
      <View class={frame}>
        <Button onPress={() => rendered.set(!rendered())}>{rendered() ? "Native PDF" : "Caller pages"}</Button>
        <PdfViewer
          name="guide.pdf"
          src={sample}
          pageCount={2}
          pages={
            rendered()
              ? Array.from({ length: 4 }, (_, i) => ({
                  width: 595,
                  height: 842,
                  text: `Page ${i + 1}\nAcme guide\nFind this example across four pages.`,
                }))
              : undefined
          }
          onLoad={() => loaded.set(true)}
        />
        <Text>{loaded() ? "PDF loaded" : "Loading PDF"}</Text>
      </View>
    );
  },
};
