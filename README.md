# Rustier

Rustier is a Vite/tsdown plugin that lets you write Rust code in JavaScript and easily package it.

```ts
import { rs } from 'rustier'

const text = 'The quick brown fox'
const words = rs`
  let text: String = ${text};
  text.split_whitespace().count() as u32
`
console.log(words) // 4
```

[Try in the playground](https://rustier.dev/playground) without installing a toolchain.

## Use with vite

Install the rustier plugin in your Vite project:

```sh
npm install --save-dev rustier
```

Add the plugin to `vite.config.ts`, alongside any existing plugins:

```ts
import { defineConfig } from 'vite'
import rustier from 'rustier/vite'

export default defineConfig({ plugins: [rustier()] })
```

## Use with tsdown

Install the rustier plugin in your tsdown project:

```sh
npm install --save-dev rustier
```

Add the plugin to `tsdown.config.ts`, alongside any existing plugins:

```ts
import { defineConfig } from 'tsdown'
import rustier from 'rustier/tsdown'

export default defineConfig({ plugins: [rustier()] })
```

## License

MIT
