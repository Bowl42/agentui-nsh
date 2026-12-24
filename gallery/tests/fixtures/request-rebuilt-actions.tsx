import { Window } from "nsh/desktop";
import { AgentApp, AgentAppHeader, AgentAppPage, AgentRequest } from "agentui-nsh";
import { cleanup, mount, signal, Storage, View } from "nsh";
mount(() => {
  const now = signal(0);
  const timer = setInterval(() => { now.set(now()+1); void Storage.setItem("ticked","yes"); }, 100);
  cleanup(() => clearInterval(timer));
  return <Window titleBar={{ style: "hidden" }} id="request-rebuilt-actions" title="Request" defaultSize={{width:1100,height:760}}>
  <AgentApp titlebar sidebar={<View />} defaultSidebarWidth={288}><AgentAppHeader title="Pair device"/><View class="flex-1 min-h-0"><View style={{height:80}}/>
  <AgentAppPage testID="pair-device" title="Pair a device">
    <View style={{height:450}} />
    <AgentRequest title="Ask" description="Desc" actions={[
      {label:"Deny",variant:"outline",disabled:now()<0,onPress:()=>void Storage.setItem("answered","deny")},
      {label:"Allow",disabled:now()<0,onPress:()=>void Storage.setItem("answered","allow")},
    ]} />
  </AgentAppPage></View></AgentApp>
</Window>;});
