// Source dot, plus and check badges follow the avatar size context.
// agentui's idiom: a badge's icon is its child (the TSX library's `icon` prop is not agentui's).
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Avatar, AvatarBadge, AvatarFallback, Icon } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", row: "flex-row gap-4" };
mount(() => (
  <Window id="main" title="Avatar badges" defaultSize={{ width: 400, height: 300 }}>
    <View class={classes.root}>
      {([undefined, "Add01", "Tick02"] as const).map((icon, i) => (
        <View class={classes.row}>
          {(["sm", "default", "lg"] as const).map((size) => (
            <Avatar
              testID={`avatar-${i}-${size}`}
              size={size}
              name="sam"
              fallback={<AvatarFallback>SA</AvatarFallback>}
            >
              <AvatarBadge testID={`badge-${i}-${size}`} variant={i === 0 ? "success" : "default"}>
                {icon && <Icon name={icon} />}
              </AvatarBadge>
            </Avatar>
          ))}
        </View>
      ))}
    </View>
  </Window>
));
