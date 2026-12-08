import node from '@astrojs/node';
import { defineConfig } from 'astro/config';
import rustier from 'rustier/vite';

export default defineConfig({
  output: 'server',
  adapter: node({ mode: 'standalone' }),
  vite: { plugins: [rustier()] }
});
