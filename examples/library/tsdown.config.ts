import { defineConfig } from "tsdown";
import rustier from "rustier/tsdown";

export default defineConfig({
  plugins: [rustier({
    targets: 'recommended',
    distribution: 'inline' // change to "npm" in a real project
  })],
  dts: true,
  sourcemap: true,
});
