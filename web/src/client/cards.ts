/** The detail cards of the two registry figures. The build writes the first; the figures write the rest. */
const escape = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");

export const refusalCard = (code: string, [statement, retry, exit]: readonly [string, string, number]) =>
  `<small>FQUARRY-REF-${code}</small><b>${escape(statement)}</b><dl><dt>What to do</dt><dd>${escape(retry)}</dd><dt>Exit code</dt><dd>${exit}</dd></dl>`;

export const sourceCard = (name: string, licence: string, [publisher, cadence, url]: readonly [string, string, string]) =>
  `<small>${escape(licence)}</small><b>${escape(name)}</b><dl><dt>Published by</dt><dd>${escape(publisher)}</dd><dt>Updated</dt><dd>${escape(cadence)}</dd></dl><a class="txt" href="${escape(url)}">Open the source</a>`;
