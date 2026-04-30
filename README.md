# creo-views

> Creo ecosystem の content viewers — **parse → AST → render** pipeline を format ごとに集約。

`creo-ui` が **視覚的定数の SSOT** (token / component) を担う counterpart として、 `creo-views` は **content render の SSOT** を担う。 Markdown / Mermaid / (将来) image / pdf / kdl / json / csv 等の形式を、 同じ pipeline 構造で扱う。

## Layout

```
chronista-club/creo-views
├── Cargo.toml             ← Cargo workspace
├── package.json           ← single npm package "creo-views" (subpath exports)
├── crates/
│   ├── creo-md/           ← Markdown parser → mdast (Rust)
│   ├── creo-md-wasm/      ← WASM bridge for browser
│   └── creo-mermaid/      ← Mermaid AST + layout (Phase 1: flowchart)
└── src/
    ├── md/                ← npm subpath: creo-views/md
    └── mermaid/           ← npm subpath: creo-views/mermaid
```

## Usage (npm consumer)

```ts
import { parse, type MdNode } from 'creo-views/md'
const ast: MdNode = await parse('# hello\n\nworld')

import { parse as parseMermaid } from 'creo-views/mermaid'
const diagram = parseMermaid('graph TD\n  A --> B')
```

## Status

| crate | layer | status |
|---|---|---|
| `creo-md` | parser (Rust) | ✅ CommonMark + GFM + frontmatter + admonition + wiki-link |
| `creo-md-wasm` | WASM bridge | ✅ `parse()` / `parse_to_json()` |
| `creo-mermaid` | parser + layout | ⚠ Phase 1 skeleton (flowchart 型定義のみ、 parse 未実装) |
| `creo-views/md` | npm renderer | ⚠ types only (renderer 次 PR) |
| `creo-views/mermaid` | npm renderer | ⚠ stub |

## Roadmap

| Phase | scope |
|---|---|
| **0.1** | repo skeleton + creo-md (vp-mdast から抽出) + creo-mermaid stub |
| **0.2** | creo-mermaid Phase 1 = flowchart parse + layout + SVG |
| **0.3** | creo-views/md SolidJS / Web Component renderer |
| **0.4** | creo-views consumer = creo-ui の md-view package、 creo-memories migration |
| **0.5+** | image / pdf / kdl / json / csv viewer 拡張 |

## Origin

`creo-md` / `creo-md-wasm` は [vantage-point](https://github.com/chronista-club/vantage-point) の `vp-mdast` / `vp-mdast-wasm` (2026-03-12 着手) から抽出・rename したもの。 抽出時の VP 側 dependency は v0.1 release 後に creo-md に切り替え予定。

## License

Dual-licensed under MIT OR Apache-2.0.
