import rustier from 'rustier/vite';

export default defineNuxtConfig({
  vite: { plugins: [rustier()] }
});
