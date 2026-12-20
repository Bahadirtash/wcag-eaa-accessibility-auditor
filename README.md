# 🦀 EU EAA 2025/2026 & ADA WCAG 2.2 AA Accessibility Compliance Auditor (`100% Rust`)

<!-- BAHATECH-MULTI-CHANNEL-START -->
## Enterprise Offline License, Cloud API & AI Agent Endpoint

- **Full Offline Lifetime License (`$0/mo`, zero cloud upload):** [AccessShield EU — EAA WCAG 2.2 AA Auditor & Statement Generator — $149](https://omni.bahatechsoftware.com/eu-eaa-wcag-auditor.html)  
  *Need all 14 compliance & cybersecurity suites + Chrome MV3 Extensions?* [Omni All-14 Master Pass — $499](https://omni.bahatechsoftware.com/#bundle)
- **Hosted Cloud API (Pay-Per-Event, zero setup):** [Apify Store — `bahatech/wcag-eaa-accessibility-auditor`](https://apify.com/bahatech/wcag-eaa-accessibility-auditor)
- **AI Agent Pay-Per-Call (`x402` v2 Base Mainnet USDC, PayAI Bazaar indexed):** [`https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app`](https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app)

### Run as a CI/CD GitHub Action (`$0`)
```yaml
name: Compliance Check
on: [push, pull_request]
jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Bahadirtash/wcag-eaa-accessibility-auditor@v1
        with:
          target_url: "https://example.com"
```

<!-- BAHATECH-MULTI-CHANNEL-END -->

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

<!-- BAHATECH-ECOSYSTEM-START -->

## Official Packages, Extensions & Pro License

- **crates.io (100% Pure Rust CLI):** `cargo install wcag-eaa-accessibility-auditor` — [https://crates.io/crates/wcag-eaa-accessibility-auditor](https://crates.io/crates/wcag-eaa-accessibility-auditor)
- **Glama.ai MCP Directory:** [https://glama.ai/mcp/servers/@Bahadirtash/wcag-eaa-accessibility-auditor](https://glama.ai/mcp/servers/@Bahadirtash/wcag-eaa-accessibility-auditor)
- **Mozilla Firefox Add-on:** [https://addons.mozilla.org/en-US/firefox/addon/eu-eaa-wcag-extension/](https://addons.mozilla.org/en-US/firefox/addon/eu-eaa-wcag-extension/)
- **Open VSX (Cursor / Windsurf / VSCodium, Verified):** [https://open-vsx.org/extension/bahatech/accessshield-wcag-eaa](https://open-vsx.org/extension/bahatech/accessshield-wcag-eaa)
- **24/7 x402 v2 / MonetizedMCP Endpoint (Base USDC):** `https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app/mcp`
- **Interactive Compliance Guide:** [https://omni.bahatechsoftware.com/guides/eu-eaa-2019-882-wcag-audit-checklist.html](https://omni.bahatechsoftware.com/guides/eu-eaa-2019-882-wcag-audit-checklist.html)
- **Instant Pro / Master Pass License (Polar.sh — Card / Apple Pay / Google Pay):** [Buy via Polar.sh](https://buy.polar.sh/polar_cl_oLSt1GS4mkOO24PxqgT3yZP6TiEnPKrjHOPu80sKe4h) • [All 15 Suites Storefront](https://omni.bahatechsoftware.com)

<!-- BAHATECH-ECOSYSTEM-END -->
