// Exercises the breadcrumb wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { Breadcrumb, BreadcrumbList, BreadcrumbItem, BreadcrumbLink, BreadcrumbPage, BreadcrumbSeparator, BreadcrumbEllipsis, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Examples() {
  const destination = signal("App");
  return (
    <>
      <Section title="Hierarchy">
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink href="/home" openWith="app" onOpen={() => destination.set("Home")}>
                Home
              </BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbLink href="/projects" openWith="app" onOpen={() => destination.set("Projects")}>
                Projects
              </BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage>App</BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
        <Text>{`Opened: ${destination()}`}</Text>
      </Section>
      <Section title="Collapsed hierarchy">
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbLink>Home</BreadcrumbLink>
            <BreadcrumbSeparator />
            <BreadcrumbEllipsis />
            <BreadcrumbSeparator />
            <BreadcrumbPage>acme</BreadcrumbPage>
          </BreadcrumbList>
        </Breadcrumb>
      </Section>
    </>
  );
}
export const page: Page = { id: "breadcrumb", title: "Breadcrumb", group: "ui", render: Examples };
