---
name: sigmaos-session-manager2-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-session-manager2.
---

# SigmaOS-session-manager2 — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-session-manager2` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-session-manager2` |
| **Kebab** | `session-manager2` |
| **Description** | Session save/restore |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Utilities |
| **Language** | unknown |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | "sigmaos-session-manager2" |
| **Depends on** | None declared |

## 2. Current Status

- **Working State:** Implemented — see STATUS.md
- **Maturity:** implemented
- **Test Evidence:** 3 cargo #[test] cases; see STATUS.md for verification evidence
- **Next Milestone:** See STATUS.md §1 and wiki REMAINING_WORK.md backlog
- **CI Workflows:** ci.yml
- **Git State:** `main` @ b37f0e0; uncommitted changes present

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Component-Specific Rules
- **Debian Parity & Mechanism/Policy Separation:** Decouple core mechanism (`src/lib.rs`) from CLI/policy (`src/main.rs`), supporting `--help`, `--version`, `--json`, and `--dry-run`.
- **Defensive Systems Discipline:** Validate all paths against `/` and `..` traversal, reject untrusted symlinks, and use atomic file writes with RAII rollback.
- **Swappable Stack Contracts:** Keep `COMPONENT.toml` (`provides`, `depends_on`) and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.

### SigmaOS & Debian Engineering Principles
- **Architecture & Design:** SOLID (SRP, OCP, LSP, ISP, DIP), GRASP, Separation of Mechanism & Policy, Law of Demeter, CQS/CQRS, Composition over Inheritance, Gall's Law, Power of Ten, Deutsch Limit, and Rule of Three.
- **Code Quality & Safety:** `#![forbid(unsafe_code)]`, `#![deny(clippy::all)]`, DRY/KISS/YAGNI, Boy Scout Rule, Zero-Copy where practical, Fail-Fast errors, Secure Defaults, and SigmaOS-only identity (`GPL-3.0-or-later`).
- **Testing & CI/CD:** Deterministic unit + `tests/` CLI integration tests following Arrange-Act-Assert (AAA) and FIRST, including failure-path tests.


### 3.3 Build & Test Commands

```sh
./tools-sigmaos.sh check
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| GNU coreutils | CLI utilities | Multiple repos exist | `--json` output, deterministic exit codes | Add `--json` to all CLI tools |

## 5. Verification Gate (before any commit)

```sh
./tools-sigmaos.sh check
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-session-manager2`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-session-manager2-maintenance/SKILL.md
Load: skills/sigmaos-session-manager2-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
