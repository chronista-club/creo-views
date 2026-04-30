//! creo-mermaid — Mermaid diagram parser + layout
//!
//! Phase 1 scope: flowchart (graph TB / TD / LR / RL / BT) のみ。
//! Phase 2+ で sequence / class / state / ER 等を順次拡張予定。
//!
//! Pipeline:
//! - parser: mermaid 記法 → MermaidAst
//! - layout: dagre 風 DAG layout (Phase 1.5)
//! - render: SVG output は src/mermaid/ の TS 側 (DOM) もしくは将来 SVG crate

#![forbid(unsafe_code)]

use serde::Serialize;
use ts_rs::TS;

/// Mermaid ダイアグラム種別 (Phase 1 は Flowchart のみ)
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind")]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub enum MermaidAst {
    Flowchart(Flowchart),
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub struct Flowchart {
    pub direction: FlowchartDirection,
    pub nodes: Vec<FlowchartNode>,
    pub edges: Vec<FlowchartEdge>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub enum FlowchartDirection {
    /// TB / TD — 上から下
    TopDown,
    /// BT — 下から上
    BottomTop,
    /// LR — 左から右
    LeftRight,
    /// RL — 右から左
    RightLeft,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub struct FlowchartNode {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub enum NodeShape {
    /// `[label]` — 角丸長方形 (default)
    Rectangle,
    /// `(label)` — pill / stadium
    Stadium,
    /// `((label))` — circle
    Circle,
    /// `{label}` — rhombus / decision
    Diamond,
    /// `>label]` — asymmetric
    Asymmetric,
    /// `[/label/]` — parallelogram
    Parallelogram,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub struct FlowchartEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub arrow: ArrowKind,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../../src/mermaid/generated.ts")]
pub enum ArrowKind {
    /// `-->`
    Solid,
    /// `---`
    SolidNoArrow,
    /// `-.->`
    Dotted,
    /// `==>`
    Thick,
}

/// Mermaid テキストをパース。
///
/// Phase 1 は flowchart のみ。 他 diagram 種別は `Err` を返す。
pub fn parse(_text: &str) -> Result<MermaidAst, String> {
    Err("creo-mermaid: parse not yet implemented (Phase 1 stub)".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_returns_err_in_phase_1_stub() {
        let result = parse("graph TD\n  A --> B");
        assert!(result.is_err());
    }
}
