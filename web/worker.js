// Runs before the static assets: one canonical https address, no memory of a missing file, and the right type for the
// engine.
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const ours = url.hostname.endsWith("franken-aggregates.com");
    if (ours && (url.protocol === "http:" || url.hostname.startsWith("www."))) {
      url.protocol = "https:";
      url.hostname = "franken-aggregates.com";
      return Response.redirect(url.href, 308);
    }
    const response = await env.ASSETS.fetch(request);
    if (response.status === 404) {
      // While a new version goes up, a page can ask for a file a moment before it is there. The rules in `_headers`
      // would have the browser keep that answer for a year.
      const missing = new Response(response.body, response);
      missing.headers.set("Cache-Control", "no-store");
      return missing;
    }
    if (url.pathname.endsWith(".wasm") && response.ok) {
      // Streaming compilation needs application/wasm; the engine is content-hashed.
      const typed = new Response(response.body, response);
      typed.headers.set("Content-Type", "application/wasm");
      typed.headers.set("Cache-Control", "public, max-age=31536000, immutable");
      return typed;
    }
    return response;
  },
};
