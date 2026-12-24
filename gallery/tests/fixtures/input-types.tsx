// Browser input kinds map to native fields, calendar composition and the system file picker.
import { mount, signal, View, Picker } from "nsh";
import { Window } from "nsh/desktop";
import { Input, NumberInput, Button, Text, Popover, PopoverTitle, Calendar, Field, FieldLabel } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-80" };
mount(() => {
  const date = signal("2026-06-12"),
    dateOpen = signal(false),
    file = signal("No file chosen"),
    search = signal("");
  return (
    <Window id="main" title="Native input types" defaultSize={{ width: 650, height: 750 }}>
      <View class={classes.root}>
        <Field>
          <FieldLabel>Password</FieldLabel>
          <Input testID="password" accessibilityLabel="Password" type="password" placeholder="Password" />
        </Field>
        <Field>
          <FieldLabel>URL</FieldLabel>
          <Input
            testID="url"
            accessibilityLabel="URL"
            type="url"
            autoCapitalize="none"
            autoCorrect="off"
            placeholder="https://example.com"
          />
        </Field>
        <Field>
          <FieldLabel>Search</FieldLabel>
          <Input
            testID="search"
            accessibilityLabel="Search"
            enterKeyHint="search"
            onSubmit={(e) => search.set(e.value)}
          />
        </Field>
        <Text>{`Submitted: ${search()}`}</Text>
        <Field>
          <FieldLabel>Max tokens</FieldLabel>
          <NumberInput testID="tokens" accessibilityLabel="Max tokens" defaultValue={4096} min={0} step={1} />
        </Field>
        <Field>
          <FieldLabel>Date</FieldLabel>
          <Popover
            open={dateOpen()}
            onOpenChange={(e) => dateOpen.set(e.open)}
            trigger={
              <Button accessibilityLabel="Date" onPress={() => dateOpen.set(true)}>
                {date()}
              </Button>
            }
          >
            <PopoverTitle>Date</PopoverTitle>
            <Calendar
              value={date()}
              onChange={(e) => {
                if (typeof e.value === "string") date.set(e.value);
                dateOpen.set(false);
              }}
            />
          </Popover>
        </Field>
        <Field>
          <FieldLabel>File</FieldLabel>
          <Button
            accessibilityLabel="File"
            onPress={async () => {
              const picked = await Picker.pickFiles();
              if (picked[0]) file.set(picked[0].name);
            }}
          >
            Choose file
          </Button>
          <Text>{file()}</Text>
        </Field>
      </View>
    </Window>
  );
});
