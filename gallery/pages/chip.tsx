// Exercises the chip wrapper with agentui-inspired variants and sample states.
import { Chip, ChipList } from "agentui-nsh";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "chip",
  title: "Chip",
  group: "components",
  render: () => (
    <>
      {(["muted", "raised", "outline"] as const).map((variant) => (
        <Section title={variant}>
          <ChipList>
            <Chip variant={variant} icon="File01" detail="2 KB">
              example.ts
            </Chip>
            <Chip variant={variant} icon="Link01" detail="example.com">
              Documentation
            </Chip>
            <Chip variant={variant} size="md" detail="12 pages">
              A longer example file title
            </Chip>
          </ChipList>
        </Section>
      ))}
    </>
  ),
};
