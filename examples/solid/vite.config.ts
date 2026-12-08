import solid from '@solidjs/vite-plugin';
import rustier from 'rustier/vite';
import { defineConfig } from 'vite';

export default defineConfig({ plugins: [solid(), rustier()] });
