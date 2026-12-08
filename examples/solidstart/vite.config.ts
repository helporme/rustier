import { solidStart } from '@solidjs/start/config';
import { nitro } from 'nitro/vite';
import rustier from 'rustier/vite';
import { defineConfig } from 'vite';

export default defineConfig({ plugins: [solidStart(), nitro(), rustier()] });
