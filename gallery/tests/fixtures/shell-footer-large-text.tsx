// The source 125% text scenario scales copied theme tokens, rather than only mocking an accessor.
import { mount, setTheme, cleanup } from "nsh";
import theme from "../../theme.json";
import { ShellFooterStories } from "../../pages/shell-footer-stories";
mount(() => {
  const scale = 1.25;
  const sizes = Object.fromEntries(
    Object.entries(theme.cssVars.theme).map(([key, value]) => [
      key,
      key.startsWith("text-") || key.startsWith("leading-") ? `${parseFloat(String(value)) * scale}px` : value,
    ]),
  );
  setTheme({ ...theme, cssVars: { ...theme.cssVars, theme: sizes } });
  cleanup(() => setTheme(null));
  return <ShellFooterStories menu />;
});
