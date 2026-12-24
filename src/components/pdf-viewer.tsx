import { type JSX } from "nsh";

export function pdfInlineDocument(src: string): string | undefined {
  if (!/^data:application\/pdf;base64,[A-Za-z0-9+/=\s]+$/.test(src)) return undefined;
  return `<!doctype html><html><head><meta name="viewport" content="width=device-width, initial-scale=1"></head><body style="margin:0;height:100vh"><embed type="application/pdf" width="100%" height="100%" src="${src}"></body></html>`;
}

export type PdfPage = { content?: JSX.Element; thumbnail?: JSX.Element; width: number; height: number; text?: string };
