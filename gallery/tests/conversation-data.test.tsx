// Verifies exact export escaping and search bounds, including content no row needs to mount.
import { expect, open, test } from "nsh/test";
test("table converters quote delimiters and search caps normalized data", async () => {
  const app = await open("./fixtures/conversation-data.tsx", { platform: "macos", width: 900, height: 700 });
  const value = JSON.parse(app.texts().find((t) => t.startsWith('{"csv"'))!);
  expect(value.csv).toBe('Name,Count\r\n"a,b","a""b"\r\n"line\nbreak",2');
  expect(value.tsv).toBe('Name\n"a\tb"');
  expect(value.markdown).toBe("| Name | Count |\n| --- | --- |\n| a\\|b |  |\n| line<br>break | 2 |");
  expect(value.html).toBe(
    "<table><thead><tr><th>&lt;Name&gt;</th></tr></thead><tbody><tr><td>a&amp;b</td></tr></tbody></table>",
  );
  expect(value.capped.length).toBe(1000);
  expect(value.capped.more).toBe(true);
  expect(value.normalized.matches[0].id).toBe("wide");
  expect(value.normalized.matches[0].end).toBe(4);
  expect(value.sections).toEqual(["Summary", "Details"]);
});
