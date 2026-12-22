/** Two desks, one stockpile: every request goes through the project's own authorization code. */
import { latest } from "../client/engine";
import { deskRequest, OPEN } from "../client/open";
import { $, finding, range, seg } from "./lib";

/** What a refusal means here, in plain words. The code and the reason under it come from the engine. */
const WHY: Record<string, string> = {
  "FQUARRY-REF-301": "This mandate covers one simulated company. It gives no authority anywhere else, least of all over a real one.",
  "FQUARRY-REF-302": "The stock count behind this request has changed since it was read. Read it again, then ask.",
  "FQUARRY-REF-303": "The mandate this request relies on has been withdrawn.",
  "FQUARRY-REF-305": "The yard is on hold, so nothing can be reserved until someone lifts it.",
};
export default function (root: HTMLElement) {
  const view = $(root, ".desk-view");
  const title = finding(root);
  const [held, want] = [$(view, ".stock-bar .held"), $(view, ".stock-bar .want")];
  const out = $(view, "[data-reply]");
  const ask = latest("desk", (reply, q: { tons: number; used_yard: number }) => {
    view.classList.toggle("refused", !reply.ok);
    title(q.used_yard ? `${q.used_yard} tons are promised, so a request for ${q.tons} is *${reply.ok ? "reserved" : "refused"}*` : `Nothing is promised yet, and a request for ${q.tons} is *${reply.ok ? "reserved" : "refused"}*`);
    $(out, "b").textContent = reply.ok ? "Reserved" : "Refused";
    if (reply.ok) {
      $(out, "code").textContent = "";
      $(out, "p").textContent = `${q.tons} tons are held for the dispatch agent. ${OPEN.desk.ceiling - q.used_yard - q.tons} tons are left under the owner’s ceiling.`;
      return;
    }
    const code = reply.refusal?.code ?? "";
    const free = OPEN.desk.ceiling - q.used_yard;
    $(out, "code").textContent = code;
    $(out, "p").textContent =
      code === "FQUARRY-REF-304"
        ? q.tons > OPEN.desk.mandate
          ? `The dispatch agent’s own limit is ${OPEN.desk.mandate} tons.`
          : `${q.used_yard} tons are already promised, so only ${free} are left under the owner’s ceiling of ${OPEN.desk.ceiling}.`
        : WHY[code] ?? reply.refusal?.why ?? "The engine didn’t answer.";
  });
  const send = () => {
    held.style.width = `${sibling.value}%`;
    want.style.left = `${sibling.value}%`;
    want.style.width = `${Math.min(100 - sibling.value, tons.value)}%`;
    ask(deskRequest(tons.value, sibling.value, twist.value === "none" ? "" : twist.value));
  };
  const sibling = range(root, "sibling", (v) => `${v} tons`, send);
  const tons = range(root, "tons", (v) => `${v} tons`, send);
  const twist = seg(root, "twist", send);
  send();
}
