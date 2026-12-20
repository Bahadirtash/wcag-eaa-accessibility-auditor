# 🦀 EU EAA 2025/2026 & ADA WCAG 2.2 AA Accessibility Compliance Auditor (`100% Rust`)

[![Bahadirtash/wcag-eaa-accessibility-auditor MCP server](https://glama.ai/mcp/servers/Bahadirtash/wcag-eaa-accessibility-auditor/badges/score.svg)](https://glama.ai/mcp/servers/Bahadirtash/wcag-eaa-accessibility-auditor)

High-speed **100% Pure Rust** EU **European Accessibility Act (EAA — Directive 2019/882, EN 301 549)** and **US ADA Title III WCAG 2.2 Level AA** HTML compliance scanner + **Standby MCP Server (`/mcp`)**.

## Why Agencies, E-Commerce Stores & SaaS Teams Run This Actor
With mandatory **European Accessibility Act (EAA)** enforcement across EU digital commerce and surging ADA WCAG 2.2 litigation, agencies and QA pipelines need deterministic, cryptographic accessibility audits without slow headless browsers.

## WCAG 2.2 AA Criteria Audited
- **`3.1.1` Language of Page:** Verifies valid `<html lang="...">` attribute.
- **`2.4.2` Page Titled & `1.3.1` Landmarks:** Audits `<title>`, `<main>`, `<nav>`, and heading hierarchy (`<h1>`).
- **`1.1.1` Non-Text Content:** Counts total `<img>` elements vs. missing `alt` attributes.
- **`1.4.4` Resize Text / Zoom Lock Blocker:** Flags illegal `user-scalable=no` or `maximum-scale=1` viewport locks.
- **`4.1.2` Name, Role, Value:** Detects unlabeled `<input>` controls and empty `<button>` tags lacking `aria-label`.
- **Actionable Legal Risk Tier & Score (`0–100`):** Outputs `LOW`, `MEDIUM`, or `HIGH_EAA_ADA_EXPOSURE` with SHA-256 HTML evidence hash.

## Example Input JSON
```json
{
  "urls": [
    "https://omni.bahatechsoftware.com",
    "https://example.com"
  ]
}
```

## Standby AI Agent MCP Endpoint
Connect Claude Desktop, Cursor, or n8n AI Agents directly to `/mcp` (tool: `audit_wcag_eaa_urls`). Enterprise offline suite: **[omni.bahatechsoftware.com](https://omni.bahatechsoftware.com/)**.

---

## Inspect & Test Online (Glama MCP Directory)

Inspect exported MCP tool schemas on [Glama MCP Servers](https://glama.ai/mcp/servers/Bahadirtash/wcag-eaa-accessibility-auditor) or test JSON-RPC calls with [MCP Inspector](https://glama.ai/mcp/inspector).
