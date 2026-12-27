import type { Environment } from 'vite'
import { resolveTarget, type TargetOptions } from '../targets'
import { resolveCrates, type CrateOptions } from '../workspace'

/** Local crate paths are relative to Vite's root; registry dependencies take a Cargo version requirement. */
export type { CrateOptions }

/** Defaults to wasm32 for browsers and workers and `'host'` for SSR. */
export type EnvironmentOptions = Partial<TargetOptions> & {
  crates?: Record<string, CrateOptions>
  /** Defaults to debug in serve and release in build. */
  release?: boolean
}

export interface ViteOptions {
  browser?: EnvironmentOptions
  server?: EnvironmentOptions
}

export function normalizeOptions(options: ViteOptions, env: Environment, host: string) {
  const server = env.config.consumer === 'server' && !env.config.isWorker
  const profile = server ? options.server : options.browser
  const root = env.config.root
  const target = resolveTarget({
    ...profile,
    target: profile?.target ?? (server ? 'host' : 'wasm32-unknown-unknown'),
  }, host, profile?.release ?? env.mode === 'build')
  if (!server && (target.kind === 'node' || target.loading === 'node-js')) {
    throw new Error('Rustier browser and worker graphs require a Wasm target without Node.js loading')
  }
  if (target.kind === 'node' && target.target !== host) {
    throw new Error(`Rustier Vite native SSR requires the build host (${host}); use Wasm or build on the deployment platform`)
  }
  if (server && target.kind !== 'node' && !profile?.loading) target.loading = 'node-js'
  return { root, crates: resolveCrates(root, profile?.crates), targets: [target] }
}
