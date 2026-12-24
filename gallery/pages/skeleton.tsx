// Exercises the skeleton wrapper with agentui-inspired variants and sample states.
import { View } from "nsh";
import { Skeleton, SkeletonGroup, Card, CardHeader, CardContent } from "agentui-nsh/ui";
import { type Page, Section, Row } from "../page";
export const page: Page = {
  id: "skeleton",
  title: "Skeleton",
  group: "ui",
  render: () => (
    <View role="group" accessibilityLabel="Loading examples" class="gap-6">
      <Section title="Wait before showing">
        <SkeletonGroup label="Loading" class="gap-2">
          <Skeleton class="h-4 w-48" />
          <Skeleton class="h-4 w-32" />
        </SkeletonGroup>
      </Section>
      <Section title="Text">
        <Skeleton class="h-4 w-48" />
        <Skeleton class="h-4 w-64" />
        <Skeleton class="h-4 w-32" />
      </Section>
      <Section title="Avatar">
        <Row>
          <Skeleton class="size-10 rounded-full" />
          <View class="gap-2">
            <Skeleton class="h-4 w-40" />
            <Skeleton class="h-4 w-24" />
          </View>
        </Row>
      </Section>
      <Section title="Card">
        <Card class="w-80">
          <CardHeader>
            <Skeleton class="h-4 w-48" />
          </CardHeader>
          <CardContent>
            <Skeleton class="h-40 w-full" />
          </CardContent>
        </Card>
      </Section>
      <Section title="Table">
        {[0, 1, 2].map(() => (
          <Row>
            <Skeleton class="h-4 w-48" />
            <Skeleton class="h-4 w-24" />
            <Skeleton class="h-4 w-20" />
          </Row>
        ))}
      </Section>
    </View>
  ),
};
