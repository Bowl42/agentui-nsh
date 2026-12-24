// Input help, action, form and selector compositions with independent values.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Input, Select, NativeSelect, Field, FieldLabel, FieldDescription, Text, Label } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", row: "flex-row gap-2", input: "flex-1", select: "w-32" };
const currencies = [
  { value: "usd", title: "USD" },
  { value: "eur", title: "EUR" },
];
mount(() => {
  const amount = signal(""),
    currency = signal("usd"),
    phone = signal(""),
    code = signal("+1"),
    search = signal(""),
    result = signal(""),
    name = signal(""),
    endpoint = signal("");
  return (
    <Window id="main" title="Input stories" defaultSize={{ width: 800, height: 800 }}>
      <View class={classes.root}>
        <Field>
          <Label htmlFor="input-stories-username">Username</Label>
          <Input id="input-stories-username" testID="username" />
          <FieldDescription>Choose a unique username for your account.</FieldDescription>
        </Field>
        <View class={classes.row}>
          <Input
            accessibilityLabel="Amount"
            class={classes.input}
            value={amount()}
            onValueChange={(e) => amount.set(e.value)}
          />
          <Select
            accessibilityLabel="Currency"
            class={classes.select}
            items={currencies}
            value={currency()}
            onChange={(e) => currency.set(e.value ?? "")}
          />
        </View>
        <View class={classes.row}>
          <Input
            accessibilityLabel="Phone number"
            class={classes.input}
            value={phone()}
            onValueChange={(e) => phone.set(e.value)}
          />
          <NativeSelect
            accessibilityLabel="Country code"
            class={classes.select}
            items={[
              { value: "+1", title: "+1" },
              { value: "+44", title: "+44" },
            ]}
            value={code()}
            onChange={(e) => code.set(e.value ?? "")}
          />
        </View>
        <View class={classes.row}>
          <Input
            accessibilityLabel="Search chats"
            class={classes.input}
            value={search()}
            onValueChange={(e) => search.set(e.value)}
          />
          <Button onPress={() => result.set(search())}>Search</Button>
        </View>
        <Field>
          <Label htmlFor="input-stories-agent-name">Agent name</Label>
          <Input id="input-stories-agent-name" value={name()} onValueChange={(e) => name.set(e.value)} />
        </Field>
        <Field>
          <Label htmlFor="input-stories-endpoint">Endpoint</Label>
          <Input id="input-stories-endpoint" value={endpoint()} onValueChange={(e) => endpoint.set(e.value)} />
          <FieldDescription>Where the agent sends its runs.</FieldDescription>
        </Field>
        <Button onPress={() => result.set(`${name()} ${endpoint()}`)}>Save</Button>
        <Text>{`Result: ${result()}`}</Text>
        <Text>{`Values: ${amount()} ${currency()} ${phone()} ${code()}`}</Text>
      </View>
    </Window>
  );
});
