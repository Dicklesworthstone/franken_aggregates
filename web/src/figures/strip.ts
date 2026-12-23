/** Rock to road, live. The photograph of it stays wherever there is no WebGL or data to spare. */
import { $, script, stage } from "./lib";

export default function (root: HTMLElement) {
  void stage(root, async () => {
    const { strip } = await script(() => import("./_strip3d"));
    await strip(root, $<HTMLCanvasElement>(root, "canvas"));
    // The photograph goes once the first frame is there.
    root.classList.add("lit");
  });
}
