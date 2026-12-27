# Rustier agent guide

This guide is for AI agents working in the repository. The rules are intended to force the preferred code style by maintainers.

**Important:** Read the ./README.md for more details about the project. If relevant, read also the:
 1. `crates/compiler/AGENTS.md`
 2. `packages/site/AGENTS.md`

## General rules
- Never ever change the README.md or any other public documentaiton without consent. Notify the developer about possible outdated information instead.
- For Rustier builds and deployments, the maintainer authorizes `docker builder prune --force` on the local Docker Desktop builder without asking again. This covers unused build cache only, not images, containers, volumes, or remote builders.
