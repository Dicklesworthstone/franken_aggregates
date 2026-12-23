/** Everything the search box and the two registry figures look up, fetched once when first needed. */
import type { Index } from "../home";
import { download } from "./again";

let got: Promise<Index> | undefined;
export const pageIndex = () => {
  got ??= download(document.body.dataset.index!, (r) => r.json() as Promise<Index>);
  // The next search asks anew.
  got.catch(() => (got = undefined));
  return got;
};
