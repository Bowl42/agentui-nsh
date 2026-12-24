// Exercises the stat wrapper with agentui-inspired variants and sample states.
import { StatGrid, Stat, StatLabel, StatValue, StatDetail, FactList, Fact } from "agentui-nsh";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "stat",
  title: "Stat",
  group: "components",
  render: () => (
    <>
      <Section title="Headline values">
        <StatGrid>
          <Stat>
            <StatLabel>Requests this month</StatLabel>
            <StatValue>1,240</StatValue>
            <StatDetail>12% more than last month</StatDetail>
          </Stat>
          <Stat>
            <StatLabel>Success rate</StatLabel>
            <StatValue>99.8%</StatValue>
            <StatDetail>Across the example workspace</StatDetail>
          </Stat>
        </StatGrid>
      </Section>
      <Section title="Facts">
        <FactList>
          <Fact label="Plan">Example</Fact>
          <Fact label="Seats">4</Fact>
          <Fact label="Renews">1 Dec</Fact>
        </FactList>
      </Section>
    </>
  ),
};
