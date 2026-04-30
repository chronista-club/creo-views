/**
 * creo-views/mermaid — Mermaid diagram parser + renderer
 *
 * Phase 1: flowchart のみ対応 (parse / layout / SVG render は次の PR で実装)。
 */

export * from './generated'

export const PHASE = 'phase-1-stub' as const

export function parse(_text: string): never {
  throw new Error('creo-views/mermaid: parse not yet implemented (Phase 1 stub)')
}
