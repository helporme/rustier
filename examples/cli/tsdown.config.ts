import { defineConfig } from 'tsdown';
import rustier from 'rustier/tsdown';

export default defineConfig({ entry: { cli: 'src/cli.ts' }, plugins: [rustier()], dts: false });
