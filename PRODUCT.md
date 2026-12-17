# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Devs and creators (it will be a public product) who juggle several projects and want AI agents to do real work inside them: code, docs, content. They open the app during the working day to delegate tasks and check what came back. They know the technical vocabulary (model, tokens, API key), but the app has to explain itself to someone who has never used it.

## Product Purpose
A desktop app where each project starts with a team of preconfigured AI agents (orchestrator, architect, front-end, back-end, reviewer, documenter…). The user tunes, adds or removes these agents per project. A task goes to an agent, which writes files into the project and leaves a report. Success means real deliveries (files written, a report) at the lowest possible cost.

## Positioning
- Agents per project, already configured, with no setup from scratch.
- Any AI, by account login (a subscription the user already pays for: Claude Code, Codex, Gemini CLI) or by API key (Anthropic, OpenAI, Gemini, Groq, DeepSeek, OpenRouter, xAI, Mistral), plus local Ollama.
- Economy as a mechanism: local cost-based routing, paid subscription first, monthly budgets (global, per project, per agent), lean context and caching.

## Operating Context
- Windows desktop (Tauri 2), used alongside the editor and the project folder.
- The center of use is the **Delivery panel**: what the agents delivered, in which project, by which agent, with which AI, files, tokens, cost and status.
- Secondary screens: new task (with route/cost preview and live progress), the project's agents, project context, providers/keys/catalog, economy settings.
- Optional integration with Obsidian (a note per project).

## Capabilities and Constraints
- Back-end in Rust, front-end in vanilla TypeScript + CSS (no framework), Vite.
- Keys go in the Windows Credential Manager and never reach the UI.
- Deliveries in `.agentes-hub/` inside each project: `entregas.jsonl`, `relatorios/`, `backup/`.
- Model prices are editable estimates.
- Open: multi-agent pipeline (the orchestrator triggering steps).

## Evidence on Hand
- A real working test: deliveries made through a Claude Code account (README by the Documentador/Haiku, index.html by the Front-end/Sonnet), with tokens and cost recorded.
- There are no users, testimonials or metrics yet; do not invent them.

## Product Principles
1. The result shows: every delivery is visible, traceable and openable (files, report).
2. Cost is always in sight: money and tokens are never hidden behind a click.
3. High density without noise: a lot of information per screen, organized for scanning.
4. Light and fast: no effect that weighs down or slows use.
5. Works for newcomers: a public product, clear for people opening it for the first time.
