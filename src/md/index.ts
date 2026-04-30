/**
 * creo-views/md — Markdown parser + (future) renderer
 *
 * AST type は creo-md crate (Rust) を ts-rs で auto-gen。
 * WASM-backed parse() は crates/creo-md-wasm を bun run build:wasm:md で
 * dist/wasm/md/ に出してから wire-up する (次 commit)。
 */

export * from './generated'
