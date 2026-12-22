/**
 * Just enough WASI preview1 to run the engine: stdin, stdout, stderr, a clock and exit.
 * It has no files, no arguments and no network, so a request can only compute.
 */
class Exit {
  constructor(readonly code: number) {}
}
const OK = 0;
const EBADF = 8;
const ENOSYS = 52;

/** Runs the command module once: `stdin` in, its stdout back as text. */
export async function run(module: WebAssembly.Module, stdin: string): Promise<string> {
  const input = new TextEncoder().encode(stdin);
  let at = 0;
  let memory!: WebAssembly.Memory;
  const view = () => new DataView(memory.buffer);
  const bytes = () => new Uint8Array(memory.buffer);
  const streams = { 1: [] as Uint8Array[], 2: [] as Uint8Array[] };
  const text = (parts: Uint8Array[]) => {
    const d = new TextDecoder();
    return parts.map((p) => d.decode(p, { stream: true })).join("") + d.decode();
  };
  /** Visits each buffer of a scatter/gather list and stores the total moved. */
  const each = (iovs: number, count: number, total: number, move: (ptr: number, len: number) => number) => {
    let n = 0;
    for (let i = 0; i < count; i++) {
      n += move(view().getUint32(iovs + i * 8, true), view().getUint32(iovs + i * 8 + 4, true));
    }
    view().setUint32(total, n, true);
    return OK;
  };
  const none = (count: number, size: number) => {
    view().setUint32(count, 0, true);
    view().setUint32(size, 0, true);
    return OK;
  };
  const wasi: Record<string, (...a: any[]) => number> = {
    args_sizes_get: none,
    args_get: () => OK,
    environ_sizes_get: none,
    environ_get: () => OK,
    fd_write: (fd: 1 | 2, iovs, count, total) =>
      streams[fd] ? each(iovs, count, total, (ptr, len) => (streams[fd].push(bytes().slice(ptr, ptr + len)), len)) : EBADF,
    fd_read: (fd, iovs, count, total) =>
      fd
        ? EBADF
        : each(iovs, count, total, (ptr, len) => {
            const chunk = input.subarray(at, at + len);
            bytes().set(chunk, ptr);
            at += chunk.length;
            return chunk.length;
          }),
    fd_close: () => OK,
    fd_fdstat_get(fd, ptr) {
      if (fd > 2) return EBADF;
      bytes().fill(0, ptr, ptr + 24);
      view().setUint8(ptr, 2);
      return OK;
    },
    fd_prestat_get: () => EBADF,
    random_get: (ptr, len) => (crypto.getRandomValues(bytes().subarray(ptr, ptr + len)), OK),
    clock_time_get: (_id, _precision, ptr) => (view().setBigUint64(ptr, BigInt(Date.now()) * 1_000_000n, true), OK),
    sched_yield: () => OK,
    proc_exit(code) {
      throw new Exit(code);
    },
  };
  const instance = await WebAssembly.instantiate(module, {
    wasi_snapshot_preview1: new Proxy(wasi, { get: (t, name: string) => t[name] ?? (() => ENOSYS) }),
  });
  memory = instance.exports.memory as WebAssembly.Memory;
  let code = 0;
  try {
    (instance.exports._start as () => void)();
  } catch (e) {
    if (!(e instanceof Exit)) throw Error(`the engine stopped: ${text(streams[2]) || String(e)}`);
    code = e.code;
  }
  if (code) throw Error(`the engine exited ${code}: ${text(streams[2])}`);
  return text(streams[1]);
}
