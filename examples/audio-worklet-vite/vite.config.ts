import { defineConfig } from 'vite'
import rustier from 'rustier/vite'

export default defineConfig({
  plugins: [rustier({
    browser: { target: 'wasm32-unknown-unknown', loading: 'manual' },
  })],
})
