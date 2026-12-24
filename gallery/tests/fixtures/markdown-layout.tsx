// Exercises narrow native list and table layout with synthetic multilingual content.
import { mount, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
const narrowClass = "w-120";
mount(() => (
  <Window id="layout" title="Markdown layout">
    <Scroll class={rootClass}>
      <View class={narrowClass}>
        <Markdown testID="cjk">
          {
            "| # | 部品 | 内容 | 利用者 | 移行元 |\n| - | -- | -- | -- | -- |\n| 1 | 通信形式の型定義 | 四種類の形式の要求、応答、ストリームのイベントを、そのままの形で読み書きする | すべて | acme、web |\n| 2 | ストリーム分割 | 上限つきの SSE の読み書きと、イベントストリーム | すべて、ゲートウェイのみ | acme の frame |"
          }
        </Markdown>
      </View>
    </Scroll>
  </Window>
));
