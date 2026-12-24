# Desktop windows in a JS consumer

`App.tsx` mounts the example in a `Window` from `nsh/desktop`. For an
`AgentApp` shell with its own titlebar, replace the mount block with the
following and add `AgentApp` to the existing `agentui/native` import.

```tsx
mount(() => (
  <Window id="main" title="Acme Consumer" titleBar={{ style: "hidden" }}>
    <AgentApp titlebar>
      <App />
    </AgentApp>
  </Window>
));
```

Keep the window ID, sizes and other window options on `Window`. Omit
`defaultSize` to inherit the launch size. JS `mount` recognizes this
declaration and provides the window to the shell and its children.
Rust apps can use `agentui::components::agent_app_window()` directly.
