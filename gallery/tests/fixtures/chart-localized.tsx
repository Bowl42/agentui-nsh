// Source localization contract: Japanese labels and dates in a narrow usage card.
import { mount, View, Scroll, setTheme } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "agentui-nsh/ui";
import theme from "../../theme.json";
import { UsageChart, type UsageLabels } from "../../examples/usage-chart";
const labels: UsageLabels = {
  title: "使用量",
  description: "入力と出力のトークン",
  range: "期間",
  ranges: { "24h": "24 時間", "7d": "7 日", "30d": "30 日" },
  input: "入力",
  output: "出力",
  total: "合計",
  calls: (n) => `${n} 回の呼び出し`,
  empty: "まだ使用量はありません",
  emptyHint: "この期間の呼び出しがここに表示されます。",
  time: "時刻",
  callCount: "呼び出し",
};
const classes = { root: "p-4 gap-4", card: "w-80", controls: "flex-row gap-2" };
mount(() => (
  <Window id="main" title="Localized usage" defaultSize={{ width: 600, height: 800 }}>
    <Scroll>
      <View class={classes.root}>
        <View class={classes.controls}>
          {[16, 20.5714].map((size) => (
            <Button
              onPress={() =>
                setTheme({
                  ...theme,
                  cssVars: {
                    ...theme.cssVars,
                    theme: {
                      ...theme.cssVars.theme,
                      "text-xs": `${(12 * size) / 16}px`,
                      "leading-xs": `${size}px`,
                      "text-sm": `${(14 * size) / 16}px`,
                      "leading-sm": `${(20 * size) / 16}px`,
                    },
                  },
                })
              }
            >{`Reader ${size}`}</Button>
          ))}
        </View>
        <View class={classes.card}>
          <UsageChart locale="ja-JP" scale={100} labels={labels} />
        </View>
      </View>
    </Scroll>
  </Window>
));
