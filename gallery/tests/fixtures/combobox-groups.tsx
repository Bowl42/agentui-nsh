// Native grouping paints headings, but its API exposes no section container or footer.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Combobox } from "agentui-nsh/ui";
const classes = { root: "p-6 w-96" };
mount(() => (
  <Window id="main" title="Grouped regions" defaultSize={{ width: 650, height: 500 }}>
    <View class={classes.root}>
      <Combobox
        accessibilityLabel="Region"
        inputTestID="region"
        items={[
          { value: "eu-west", title: "eu-west", group: "Europe" },
          { value: "eu-central", title: "eu-central", group: "Europe" },
          { value: "us-east", title: "us-east", group: "Americas" },
        ]}
      />
    </View>
  </Window>
));
