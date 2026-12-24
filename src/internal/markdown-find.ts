import type { TextViewBlock, TextViewDocument } from "nsh/base";

export type MarkdownMatch = { start: number; end: number };

export function revealMarkdownCode(document: TextViewDocument, source: string, match: MarkdownMatch) {
  const fences: { code: string; start: number; end: number }[] = [];
  const lines = [...source.matchAll(/[^\n]*(?:\n|$)/g)];
  for (let i = 0; i < lines.length; i++) {
    const opening = /^ {0,3}(`{3,}|~{3,})(.*)\r?\n?$/.exec(lines[i][0]);
    if (!opening || (opening[1][0] === "`" && opening[2].includes("`"))) continue;
    const start = lines[i].index! + lines[i][0].length;
    let end = source.length;
    const closing = new RegExp(`^ {0,3}${opening[1][0]}{${opening[1].length},}[ \\t\\r]*(?:\\n)?$`);
    while (++i < lines.length) {
      if (closing.test(lines[i][0])) {
        end = lines[i].index!;
        break;
      }
    }
    fences.push({ code: source.slice(start, end).replace(/\r\n/g, "\n").replace(/\n$/, ""), start, end });
  }
  let cursor = 0;
  let line: number | undefined;
  const id = "markdown-find-target";
  const visit = (blocks: TextViewBlock[]): TextViewBlock[] =>
    blocks.map((block) => {
      if (block.type === "codeBlock") {
        const index = fences.findIndex((fence, i) => i >= cursor && fence.code === block.code);
        if (index < 0) return block;
        cursor = index + 1;
        const fence = fences[index];
        if (match.start >= fence.start && match.end <= fence.end) {
          line = source.slice(fence.start, match.start).split("\n").length - 1;
          return { ...block, id };
        }
      }
      if (block.type === "list")
        return { ...block, items: block.items.map((item) => ({ ...item, children: visit(item.children) })) };
      if (block.type === "blockquote" || block.type === "details") return { ...block, children: visit(block.children) };
      return block;
    });
  const mapped = { ...document, blocks: visit(document.blocks) };
  return { document: mapped, id, line, term: source.slice(match.start, match.end) };
}
