// Navigation panels and direct links with app-owned navigation.
import { signal, View } from "nsh";
import { NavigationMenu, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
function Demo() {
  const destination = signal("No destination");
  return (
    <View class="gap-6">
      <NavigationMenu
        label="Docs"
        onNavigate={(event) => destination.set(event.href)}
        items={[
          {
            id: "start",
            title: "Getting started",
            links: [
              {
                id: "introduction",
                title: "Introduction",
                href: "#introduction",
                description: "Learn how the sample workspace works.",
              },
              {
                id: "installation",
                title: "Installation",
                href: "#installation",
                description: "Set up a sample workspace.",
              },
            ],
          },
          {
            id: "concepts",
            title: "Concepts",
            links: [
              { id: "runs", title: "Runs", href: "#runs", description: "Review the steps of a run." },
              { id: "tools", title: "Tools", href: "#tools" },
              { id: "unavailable", title: "Unavailable", href: "#unavailable", disabled: true },
            ],
          },
          { id: "docs", title: "Documentation", href: "#docs" },
        ]}
      />
      <Text>{destination()}</Text>
    </View>
  );
}
export const page: Page = { id: "navigation-menu", title: "Navigation menu", group: "ui", render: () => <Demo /> };
