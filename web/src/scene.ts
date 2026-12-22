/** Rock to road: the whole business in one view, from the face to the job. Each stage is a column a card can light. */
const STAGES: [id: string, name: string, from: number, to: number][] = [
  ["face", "Face", 0, 15],
  ["crush", "Crusher", 15, 32],
  ["screen", "Screens", 32, 41.5],
  ["pile", "Stockpiles", 41.5, 70],
  ["scale", "Scale", 70, 84],
  ["road", "Road", 84, 91.5],
  ["job", "Job", 91.5, 100],
];
export const scene = `<div class="road-scene" data-fig="strip"><img src="/media/strip.jpg" width="2400" height="572" loading="lazy" decoding="async" alt="A quarry in one long view: a drill and a loader at the rock face, a crusher, a screen, four stackers over their piles, a truck on the scale, the road, and a crane setting a bridge girder."><canvas aria-hidden="true"></canvas><ol>${STAGES.map(([id, name, from, to]) => `<li data-stage="${id}" style="left:${from}%;width:${to - from}%">${name}</li>`).join("")}</ol></div>`;
