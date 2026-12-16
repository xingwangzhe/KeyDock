import { colorScheme, setTheme } from "nsh";
// High contrast adaptation of GPUI Kit Default for nsh/base.
export const light = {
  background: "#ffffff",
  foreground: "#09172b",
  muted: "#e8eff8",
  "muted-foreground": "#283c57",
  border: "#57718f",
  primary: "#0044a6",
  "primary-foreground": "#ffffff",
  secondary: "#ffffff",
  "secondary-foreground": "#003878",
};
export const dark = {
  background: "#142237",
  foreground: "#ffffff",
  muted: "#071120",
  "muted-foreground": "#d5e5fc",
  border: "#90afd9",
  primary: "#9bceff",
  "primary-foreground": "#06152a",
  secondary: "#071120",
  "secondary-foreground": "#d8edff",
};
setTheme({ cssVars: { light, dark } });
export function tone(key: keyof typeof light) {
  return (colorScheme() === "dark" ? dark : light)[key];
}
