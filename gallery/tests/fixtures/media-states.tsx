import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Attachment, AttachmentTrigger } from "agentui-nsh/ui";
import * as native from "agentui/native";

mount(() => (
  <Window id="main" title="Media states">
    <View class="p-4 gap-2">
      <View testID="half" class="size-1 bg-muted/50" />
      <View testID="full" class="size-1 bg-muted" />
      <Attachment testID="face"><AttachmentTrigger label="Open notes" /></Attachment>
      <native.Attachment testID="native"><native.AttachmentTitle>File</native.AttachmentTitle><native.AttachmentTrigger accessibilityLabel="Open file" /></native.Attachment>
      <native.Attachment testID="filled" variant="filled"><native.AttachmentTitle>Report</native.AttachmentTitle><native.AttachmentTrigger accessibilityLabel="Open report" /></native.Attachment>
      <Attachment testID="tile" variant="tile"><AttachmentTrigger label="Open image" /></Attachment>
      <native.Attachment testID="passive"><native.AttachmentTitle>Notes</native.AttachmentTitle></native.Attachment>
      <native.Attachment state="idle"><native.AttachmentMedia testID="idle" variant="image" /></native.Attachment>
      <native.Attachment state="done"><native.AttachmentMedia testID="done" variant="image" /></native.Attachment>
      <native.Chip class="w-32">
        <View testID="primary" class="w-20 h-4 shrink" />
        <native.ChipDetail testID="detail">Long secondary description</native.ChipDetail>
      </native.Chip>
    </View>
  </Window>
));
