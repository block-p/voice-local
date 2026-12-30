/* tslint:disable */
/* eslint-disable */

/**
 * JavaScript-facing handle returned by [`mount_rune_island`].
 *
 * Supports multiple independent islands on one page and idempotent [`Self::unmount`] (safe under
 * React `<StrictMode>` mount → unmount → remount cycles). Dropping the handle also unmounts the
 * island and removes any Rune-owned child `<canvas>`.
 */
export class JsIslandHandle {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Whether the underlying island is currently mounted and has not been unmounted.
     */
    is_mounted(): boolean;
    /**
     * Registered name of this island.
     */
    name(): string;
    /**
     * Unmounts the island, detaching its observers, listeners, and runtime, and removing any
     * `<canvas>` Rune created inside a container host element. Safe to call more than once.
     */
    unmount(): void;
    /**
     * Delivers a JSON-encoded props update to the island.
     *
     * Returns an error if the handle has already been unmounted or if parsing `props_json` fails.
     */
    update(props_json: string): void;
}

export function fallback_style(index: number, style_index: number): string;

export function fallback_styles(): string;

export function fallback_sync(transcript: string, pauses: Uint32Array | number[], mode: string): string;

export function fallback_toggle(index: number): string;

export function languages(names: string[]): void;

export function level(value: number): void;

/**
 * Mounts the registered Rune island `name` into `element`.
 *
 * `element` may be either an `HTMLCanvasElement` (mounted directly and preserved on unmount) or a
 * container `HTMLElement` (Rune creates a `100% × 100%` child `<canvas>` and removes it on
 * unmount). Passing a container element is recommended for React `<StrictMode>` so each remount
 * receives a fresh `<canvas>`. When `props_json` is omitted (`null`/`undefined`) or blank, `"{}"`
 * is passed to the island factory.
 */
export function mount_rune_island(element: Element, name: string, props_json?: string | null): JsIslandHandle;

export function start(): void;

declare function sync2(selected: number, ready: boolean, busy: boolean, live: boolean, saved: boolean, playing: boolean, audio: boolean, copied: boolean, status: string, pack: string, download: string, progress: number, elapsed: string, active: number, engine: string, engine_progress: number, engine_done: boolean): void;
export { sync2 as sync }

export function transcript(value: string, ranges: Uint32Array | number[], pauses: Uint32Array | number[]): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __rune_ensure_el_hooks: () => void;
    readonly __wbg_jsislandhandle_free: (a: number, b: number) => void;
    readonly fallback_style: (a: number, b: number) => [number, number];
    readonly fallback_styles: () => [number, number];
    readonly fallback_sync: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly fallback_toggle: (a: number) => [number, number];
    readonly jsislandhandle_is_mounted: (a: number) => number;
    readonly jsislandhandle_name: (a: number) => [number, number];
    readonly jsislandhandle_unmount: (a: number) => void;
    readonly jsislandhandle_update: (a: number, b: number, c: number) => [number, number];
    readonly languages: (a: number, b: number) => void;
    readonly level: (a: number) => void;
    readonly mount_rune_island: (a: any, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly start: () => [number, number];
    readonly sync: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number, m: number, n: number, o: number, p: number, q: number, r: number, s: number, t: number, u: number, v: number) => void;
    readonly transcript: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___u8__u32__f32__f32______true_: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__f32__f32__f32__alloc_e55a19737d9c830c___vec__Vec_u32___true_: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__alloc_e55a19737d9c830c___string__String______true_: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool______true_: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool__true_: (a: number, b: number, c: number, d: number) => number;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String______true_: (a: number, b: number, c: number, d: number) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___js_sys_d51577b5f9c212a6___Array__web_sys_ff5b7dcb8d2dd024___features__gen_ResizeObserver__ResizeObserver______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___js_sys_d51577b5f9c212a6___Function_fn_wasm_bindgen_659a30850290f032___JsValue_____wasm_bindgen_659a30850290f032___sys__Undefined___js_sys_d51577b5f9c212a6___Function_fn_wasm_bindgen_659a30850290f032___JsValue_____wasm_bindgen_659a30850290f032___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___wasm_bindgen_659a30850290f032___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_659a30850290f032___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___bool__wasm_bindgen_659a30850290f032___JsValue__true_: (a: number, b: number, c: number) => any;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___bool______true_: (a: number, b: number, c: number) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___js_sys_d51577b5f9c212a6___Array______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___rune_gpu_546449df731cd2fa___webgpu__bindings__GpuUncapturedErrorEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___web_sys_ff5b7dcb8d2dd024___features__gen_Event__Event______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___web_sys_ff5b7dcb8d2dd024___features__gen_FocusEvent__FocusEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___web_sys_ff5b7dcb8d2dd024___features__gen_FocusEvent__FocusEvent______true__23: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___web_sys_ff5b7dcb8d2dd024___features__gen_PageTransitionEvent__PageTransitionEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___web_sys_ff5b7dcb8d2dd024___features__gen_WheelEvent__WheelEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke___web_sys_ff5b7dcb8d2dd024___features__gen_WheelEvent__WheelEvent______true__26: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_659a30850290f032___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
