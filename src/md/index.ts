/**
 * creo-views/md — Markdown parser
 *
 * AST type は creo-md crate (Rust) を ts-rs で auto-gen → ./generated.ts。
 * parse() は creo-md-wasm (wasm-pack build → ./wasm/) を on-demand で初期化。
 */

import init, { parse as wasmParse, parse_to_json as wasmParseJson } from './wasm/creo_md_wasm.js'
import type { MdNode } from './generated'

export * from './generated'

let initialized: Promise<void> | null = null

/** Initialize the WASM module (lazy, called once per page). */
function ensureInit(): Promise<void> {
  if (!initialized) {
    initialized = init().then(() => undefined)
  }
  return initialized
}

/**
 * Parse Markdown text to mdast (JS object tree).
 *
 * @example
 * const ast = await parse('# hello\n\nworld')
 * // { type: 'Root', children: [...] }
 */
export async function parse(text: string): Promise<MdNode> {
  await ensureInit()
  return wasmParse(text) as MdNode
}

/** Parse Markdown text to a JSON string of mdast (debug). */
export async function parseToJson(text: string): Promise<string> {
  await ensureInit()
  return wasmParseJson(text)
}
