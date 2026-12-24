// Gallery states for the dropdown-menu pattern; sample data only.
import { signal, View } from "nsh";
import {
  Button,
  Icon,
  Text,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
} from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  const result = signal("Choose an action");
  const checked = signal(false);
  return (
    <View class="gap-6">
      <DropdownMenu
        trigger={
          <Button testID="menu-trigger" variant="outline">
            Actions
          </Button>
        }
      >
        <DropdownMenuLabel>Workspace</DropdownMenuLabel>
        <DropdownMenuItem testID="menu-copy" onPress={() => result.set("Copied")}>
          <Icon name="Copy01" />
          Copy
        </DropdownMenuItem>
        <DropdownMenuItem disabled>Unavailable</DropdownMenuItem>
        <DropdownMenuCheckboxItem
          checked={checked()}
          closeOnClick={false}
          onCheckedChange={(e) => checked.set(e.checked)}
        >
          Show details
        </DropdownMenuCheckboxItem>
        <DropdownMenuSub>
          <DropdownMenuSubTrigger>More</DropdownMenuSubTrigger>
          <DropdownMenuSubContent>
            <DropdownMenuItem>Duplicate</DropdownMenuItem>
          </DropdownMenuSubContent>
        </DropdownMenuSub>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive">Remove</DropdownMenuItem>
      </DropdownMenu>
      <Text testID="result">{result()}</Text>
    </View>
  );
}
export const page: Page = { id: "dropdown-menu", title: "Dropdown menu", group: "ui", render: () => <Demo /> };
