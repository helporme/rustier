import { ViteIcon, TsdownIcon } from '#lib/ui/components/icons';

export const bundlers = [
	{
		name: 'Vite',
		icon: ViteIcon,
		file: 'vite.config.ts',
		code: `import { defineConfig } from 'vite'
import rustier from 'rustier/vite'

export default defineConfig({
  plugins: [rustier()]
})`
	},
	{
		name: 'tsdown',
		icon: TsdownIcon,
		file: 'tsdown.config.ts',
		code: `import { defineConfig } from 'tsdown'
import rustier from 'rustier/tsdown'

export default defineConfig({
  entry: ['src/index.ts'],
  format: 'esm',
  plugins: [rustier()]
})`
	}
];
