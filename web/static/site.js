const $ = (selector, root = document) => root.querySelector(selector);

/* ---------- Header ---------- */
const bar = $(".progress i");
const courses = [...document.querySelectorAll(".top .mark [data-course]")];
let queued = 0;
function scrolled() {
  queued = 0;
  document.body.classList.toggle("scrolled", scrollY > 24);
  const room = document.documentElement.scrollHeight - innerHeight;
  const at = room > 0 ? Math.min(1, scrollY / room) : 0;
  if (bar) bar.style.transform = `scaleX(${at})`;
  // The pile in the mark is built up from the ground as the page is read.
  for (const c of courses) c.style.opacity = String(0.35 + 0.65 * Math.min(1, Math.max(0, at * 4 - Number(c.dataset.course) + 0.4)));
}
addEventListener("scroll", () => (queued ||= requestAnimationFrame(scrolled)), { passive: true });
scrolled();

const menu = $(".menu");
if (menu) {
  addEventListener("click", (event) => {
    if (menu.open && (!menu.contains(event.target) || event.target.closest("a"))) menu.open = false;
  });
  addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || !menu.open) return;
    menu.open = false;
    $("summary", menu).focus();
  });
}

/* ---------- Copy buttons ---------- */
const copied = async (text) => {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
};
for (const button of document.querySelectorAll("[data-copy]")) {
  button.addEventListener("click", async () => {
    if (!(await copied($(button.dataset.copy).textContent.trim()))) return getSelection().selectAllChildren($(button.dataset.copy));
    button.dataset.done = "";
    setTimeout(() => delete button.dataset.done, 1600);
  });
}
for (const button of document.querySelectorAll("[data-share]")) {
  const label = $("span", button);
  const said = label.textContent;
  button.addEventListener("click", async () => {
    const url = new URL(button.dataset.share, location.origin).href;
    // A phone has a share sheet; everywhere else the address goes on the clipboard.
    if (matchMedia("(pointer: coarse)").matches && navigator.share) return void navigator.share({ url }).catch(() => {});
    label.textContent = (await copied(url)) ? "Copied" : "Couldn’t copy";
    setTimeout(() => (label.textContent = said), 1600);
  });
}
