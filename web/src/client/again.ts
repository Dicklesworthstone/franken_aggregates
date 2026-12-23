/** Downloads that are tried again, for the page and for its workers: a weak connection loses one now and then. */
const WAITS = [1000, 4000];

/** Loads something, and tries twice more if it doesn't arrive. */
export async function again<T>(load: () => Promise<T>, waits = WAITS): Promise<T> {
  for (const wait of waits) {
    try {
      return await load();
    } catch {
      await new Promise((go) => setTimeout(go, wait));
    }
  }
  return load();
}

/** A data file of the site, read whole. */
export const download = <T>(url: string, read: (reply: Response) => Promise<T>, waits = WAITS) =>
  again(async () => {
    const reply = await fetch(url);
    if (!reply.ok) throw Error(`${url} answered ${reply.status}`);
    return read(reply);
  }, waits);

/**
 * Starts a worker, and starts it again if its script doesn't arrive. A new one is told everything that was said before
 * the first answer. `lost` is called when no start worked, or when a worker that had answered breaks down.
 */
export function helper<Reply>(url: string, hear: (reply: Reply) => void, lost: () => void, waits = WAITS) {
  let worker: Worker | undefined;
  let said: unknown[] | undefined = [];
  let tries = 0;
  const start = () => {
    const mine = (worker = new Worker(url, { type: "module" }));
    mine.onmessage = ({ data }: MessageEvent<Reply>) => {
      said = undefined;
      hear(data);
    };
    mine.onerror = () => {
      mine.terminate();
      worker = undefined;
      const wait = said && waits[tries++];
      if (wait === undefined) lost();
      else setTimeout(start, wait);
    };
    for (const message of said ?? []) mine.postMessage(message);
  };
  start();
  return (message: unknown) => {
    said?.push(message);
    worker?.postMessage(message);
  };
}
