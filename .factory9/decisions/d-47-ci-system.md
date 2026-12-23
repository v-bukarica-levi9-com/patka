---
id: D-47
title: "Foundation: CI system"
status: open
decision: "open. The client names the CI system (GitHub Actions, GitLab CI, Azure Pipelines, Jenkins, Bitbucket Pipelines, or none) and whether it offers a macOS ARM64 runner (needed by D-11) and a Windows x86_64 runner (needed by D-50 and D-64), and where the macOS signing identity (D-69) is kept for release builds. The foundation writes no CI file until this is answered."
decided_by: null
date: 2026-12-22
owner: client
due: 2027-01-08
---

# D-47 Foundation: CI system

## Reason

The repository holds no CI files (measured: README.md and the two spec files). A CI system is never inferred from where the repository is hosted. The intake reviewer proposed the due date.

## Alternatives

- GitHub Actions
- GitLab CI
- Azure Pipelines
- Jenkins
- Bitbucket Pipelines
- none
