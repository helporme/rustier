import { resolve } from 'node:path'

export type CrateOptions = ({ path: string } | { version: string }) & {
  /** Crate-local feature names. Default features remain enabled. */
  features?: string[]
}

export interface WorkspaceOptions {
  root: string
  crates: Record<string, CrateOptions>
}

export function resolveCrates(root: string, crates: WorkspaceOptions['crates'] = {}): WorkspaceOptions['crates'] {
  return Object.fromEntries(Object.entries(crates).map(([name, crate]) => [
    name, 'path' in crate ? { ...crate, path: resolve(root, crate.path) } : crate,
  ]))
}
