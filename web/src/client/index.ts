/** Everything the search box and the two registry figures look up, fetched once when first needed. */
import type { Index } from "../home";

let got: Promise<Index> | undefined;
export const pageIndex = () => (got ??= fetch(document.body.dataset.index!).then((r) => (r.ok ? (r.json() as Promise<Index>) : Promise.reject(Error(`The index answered ${r.status}`)))));
