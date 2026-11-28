<h1 align="center">Codium AI 2026 - AI Code Review and Test Generation for Windows 10/11</h1>

<p align="center"><i>Codium AI 2026 is installed by development teams and solo engineers who want automated unit test generation and pull request review assistance inside their existing IDE and CI workflows. This page documents the Windows build's requirements, configuration paths, CLI surface, comparison modes, and known failure modes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Codium AI 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rainstudio721.github.io/codium-ai-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Codium AI 2026 runs on Windows 10/11 as a desktop companion that indexes local repositories and exchanges structured context with hosted inference backends. It exposes the same engine through an in-IDE extension, a background indexing service, and a command-line helper.

### What It Does

Codium AI 2026 parses your repository, builds a symbol and call-graph index, and uses that index to produce candidate unit tests, behavioral summaries, and pull request review comments. Generated tests are written to disk as real framework files you can run locally.

### Who It Is For

The Windows build targets developers, QA engineers, and reviewers working in C#, TypeScript, Python, Java, and Go codebases. Teams using GitHub, GitLab, or Azure DevOps pull requests get the most value, since review suggestions attach directly to changed hunks.

### What Ships in the Build

The installer bundles the desktop shell, the local indexer service, the CLI helper (`codium.exe`), IDE connectors for VS Code and JetBrains IDEs, and a model routing configuration file. Nothing else is required to start indexing.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 or later |
| CPU | 4 cores, SSE4.2 | 8 cores or more, AVX2 |
| RAM | 8 GB | 16 GB for repos over 100k LOC |
| Display | 1280x720, 100% scaling | 1920x1080, GPU-accelerated compositing |
| Storage | 2 GB free on system drive | 10 GB SSD, plus repo working copy |
| Repository size | Up to 250k lines indexed | Up to 2M lines with index sharding enabled |

## Key Features

* **Test generation** , emits runnable unit tests for a selected function, class, or diff hunk in your configured framework.
* **PR review suggestions** , annotates changed lines with behavioral risk notes, edge-case gaps, and missing assertions.
* **Local symbol index** , builds and incrementally updates a call-graph database without uploading full source files.
* **Behavior coverage report** , maps existing tests to code paths and flags untested branches.
* **Multi-language analyzers** , supports C#, TypeScript, Python, Java, and Go parsers in one index.
* **IDE connectors** , bridges VS Code and JetBrains IDEs to the local indexer over loopback gRPC.
* **CLI batch mode** , generates tests and review reports from scripts or CI runners without the desktop shell.
* **Policy filters** , excludes paths, secrets, and generated files from indexing and outbound context.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\CodiumAI2026\config\settings.json` | Per-user engine and connector settings |
| `%LOCALAPPDATA%\CodiumAI2026\index\` | Local symbol index and shard cache |
| `%LOCALAPPDATA%\CodiumAI2026\logs\` | Rotating service and CLI logs |
| `%APPDATA%\CodiumAI2026\auth\` | Session tokens and device registration |
| `%PROGRAMDATA%\CodiumAI2026\policy\` | Machine-wide path exclusions and admin policy |
| `%PROGRAMDATA%\CodiumAI2026\models\routing.json` | Backend routing and model selection map |

| Setting | Default | Notes |
|---------|---------|-------|
| `index.autoUpdate` | `true` | Reindexes on file save; set `false` for large monorepos |
| `index.maxRepoLines` | `250000` | Raise only with SSD and 16 GB RAM |
| `review.commentStyle` | `concise` | Options: `concise`, `detailed`, `severity-only` |
| `telemetry.enabled` | `true` | Anonymous usage metrics; disabling requires restart |
| `update.channel` | `stable` | Options: `stable`, `preview`, `pinned` |
| `log.level` | `info` | Options: `error`, `warn`, `info`, `debug`, `trace` |
| `shortcut.generateTest` | `Ctrl+Alt+T` | Rebindable in settings.json only |

## Backend Comparison

| Backend | Context window | Typical latency (p50) | Local index required | When to pick |
|---------|----------------|-----------------------|----------------------|--------------|
| Hosted standard | 32k tokens | 1.8 s | Yes | Default for most repos under 500k LOC |
| Hosted extended | 128k tokens | 4.5 s | Yes | Cross-file refactors and API surfaces |
| Local routing (on-prem) | 16k tokens | 0.9 s | Yes | Air-gapped or code-residency policies |
| CI batch backend | 64k tokens | 30 s per job | No | Nightly test generation in pipelines |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Generate tests for current function | `Ctrl+Alt+T` |
| Open review panel for active PR | `Ctrl+Alt+R` |
| Reindex current workspace | `Ctrl+Shift+Alt+I` |
| Toggle suggestion inline hints | `Ctrl+Alt+H` |
| Copy last generated test to clipboard | `Ctrl+Alt+C` |
| Open CLI command palette | `Ctrl+Alt+P` |
| Show indexer status tray popup | `Ctrl+Alt+S` |
| Pause indexing until restart | `Ctrl+Shift+Alt+P` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--repo` | `path` | Root directory to index or operate on |
| `--generate-tests` | `function\|class\|diff` | Scope of test generation target |
| `--framework` | `xunit\|nunit\|jest\|pytest\|junit` | Output test framework |
| `--review` | `pr=<id>\|staged` | Run review pass on a PR or staged diff |
| `--out` | `path` | Write generated files or report to directory |
| `--exclude` | `glob` | Additional path exclusion for this run |
| `--backend` | `standard\|extended\|local\|batch` | Force a backend route |
| `--no-telemetry` | none | Disable metrics for this invocation |

```bash
codium.exe --repo C:\src\service --generate-tests diff --framework xunit --out .\tests\generated --backend standard --no-telemetry
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Completed successfully |
| `2` | Invalid arguments or missing repo path |
| `3` | Indexer unavailable or index corrupt |
| `4` | Backend rejected request (auth or policy) |
| `5` | Partial output written, generation aborted |

## Troubleshooting

### Indexer service fails to start after update

The tray icon stays gray and the review panel reports "index unavailable".

1. Open Windows Services and confirm `CodiumAI2026Indexer` is set to Automatic.
2. Delete `%LOCALAPPDATA%\CodiumAI2026\index\lock` if present.
3. Run `codium.exe --repo . --no-telemetry` once from an elevated prompt to rebuild the index header.
4. Restart the service and verify the tray popup shows a nonzero symbol count.

### Generated tests reference unresolved namespaces

Output files compile-fail because the generator guessed wrong import roots.

1. Set `index.includeRoots` in `settings.json` to your solution directory.
2. Run a full reindex with `Ctrl+Shift+Alt+I` and wait for completion.
3. Regenerate with `--frontend diff` instead of `function` to include surrounding usings.
4. Check `%LOCALAPPDATA%\CodiumAI2026\logs\generate.log` for the resolved namespace map.

### Review comments missing on large pull requests

PR panels load but show no inline suggestions above roughly 80 changed files.

1. Confirm the active backend is `extended` or `batch` in the status bar.
2. Reduce scope by reviewing staged changes first with `--review staged`.
3. Split the PR or raise `review.maxFiles` in `settings.json` above the default.
4. Inspect `logs\review.log` for `context_truncated` entries and adjust accordingly.

### Outbound requests blocked by corporate proxy

Authentication and generation both fail with exit code `4`.

1. Set `HTTPS_PROXY` in the system environment to your corporate proxy.
2. Add the Codium AI 2026 endpoints to the proxy allowlist via IT policy.
3. Switch to `--backend local` for on-prem routing if endpoints cannot be allowed.
4. Re-run `codium.exe --repo . --review staged` and confirm a `0` exit code.

## FAQ

### Does Codium AI 2026 send my full source code to the backend?

No. The indexer sends structured context (symbol references, signatures, and selected hunks), not whole files, and path exclusions in `%PROGRAMDATA%\CodiumAI2026\policy\` are honored before any upload. Local routing mode keeps all inference on-prem.

### Can I run test generation in CI without the desktop shell?

Yes. The bundled `codium.exe` helper operates headless and supports `--generate-tests`, `--review`, and `--backend batch`. CI runners need only the CLI package and an auth token stored as an environment variable.

### How does index sharding affect memory on very large monorepos?

Sharding splits the symbol graph into per-project segments loaded on demand. Enabling it cuts peak RAM by roughly 40 percent on repos over 1M lines, at the cost of a small latency increase on first query per shard.

## Notes

Codium AI 2026 is a product of CodiumAI Ltd. Windows, Visual Studio Code, JetBrains, GitHub, GitLab, and Azure DevOps are trademarks of their respective owners. Configuration paths and defaults reflect the current Windows build and may change between release channels.