// Progress labels and independent file rows follow the source story compositions.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Progress, ProgressLabel, ProgressValue, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-96", row: "gap-2" };
mount(() => (
  <Window id="main" title="Progress variants" defaultSize={{ width: 600, height: 700 }}>
    <View class={classes.root}>
      {[0, 25, 50, 75, 100].map((value) => (
        <Progress value={value} accessibilityLabel={`Step ${value}`}>
          <ProgressValue />
        </Progress>
      ))}
      <Progress value={56}>
        <ProgressLabel>Upload progress</ProgressLabel>
        <ProgressValue />
      </Progress>
      <Progress value={12} accessibilityLabel="Explicit name">
        <ProgressLabel>Visible label</ProgressLabel>
      </Progress>
      <Progress value={null} accessibilityLabel="Connecting">
        <ProgressValue />
      </Progress>
      {[
        { name: "transcript.md", value: 45, remaining: "2m 30s" },
        { name: "embeddings.parquet", value: 78, remaining: "45s" },
        { name: "tools.json", value: 100, remaining: "Complete" },
      ].map((file) => (
        <View class={classes.row}>
          <Progress value={file.value}>
            <ProgressLabel>{file.name}</ProgressLabel>
            <ProgressValue />
          </Progress>
          <Text>{file.remaining}</Text>
        </View>
      ))}
    </View>
  </Window>
));
