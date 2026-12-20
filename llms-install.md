# Installing BahaTech EU EAA & WCAG 2.2 AA Accessibility Auditor in Cline

This server is written in **100% memory-safe Rust** (`std` + `serde_json`, zero Node/Python runtime dependencies) and supports **Streamable-HTTP MCP** with SSRF IP-pinning.

## Option 1 — Zero-Install Remote Endpoint (Fastest)

Add this remote MCP server URL to your Cline `cline_mcp_settings.json`:

```json
{
  "mcpServers": {
    "wcag-eaa-accessibility-auditor": {
      "url": "https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app",
      "transportType": "streamableHttp"
    }
  }
}
```

- **Apify Store Managed Hosting:** https://apify.com/bahatech/wcag-eaa-accessibility-auditor
- **Full Offline Lifetime License ($149):** https://omni.bahatechsoftware.com/eu-eaa-wcag-auditor.html

## Option 2 — Build & Run Locally (100% Rust)

```bash
git clone https://github.com/Bahadirtash/wcag-eaa-accessibility-auditor.git
cd wcag-eaa-accessibility-auditor
cargo build --release
PORT=8080 ./target/release/wcag-eaa-accessibility-auditor
```

Then point Cline at `http://127.0.0.1:8080/mcp` using `streamableHttp` transport.
Verify health with `curl -s http://127.0.0.1:8080/health`.
