/** The first screen plays the introduction once, for people who have no project yet. */
import type { Clip } from "./clip.js";
import { load } from "./load.js";

let clip: Clip | undefined;
let begun = false;
let wanted: boolean | undefined;

export function showTour(show: boolean, french: boolean) {
  const tour = document.getElementById("tour")!;
  tour.hidden = !show;
  wanted = show ? french : undefined;
  if (!show) return clip?.stop();
  if (!clip) {
    // It comes a moment after the page. By then the page may show something else.
    void load().then(
      (later) => {
        if (!clip) {
          clip = new later.Clip();
          tour.append(clip.root);
        }
        if (wanted !== undefined) showTour(true, wanted);
      },
      () => {},
    );
    return;
  }
  if (tour.dataset.language !== String(french)) {
    tour.dataset.language = String(french);
    clip.language(french);
  }
  if (begun) return;
  begun = true;
  // The guide may already be open, with a clip of its own.
  if (!document.querySelector("dialog[open]")) clip.play();
}
