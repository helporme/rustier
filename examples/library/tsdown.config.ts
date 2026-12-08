import { defineConfig } from "tsdown";
import rustier from "rustier/tsdown";

export default defineConfig({
  plugins: [rustier({ targets: 'recommended', distribution: 'npm' })],
  dts: true,
  sourcemap: true,
});
