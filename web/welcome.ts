/** The first screen plays the introduction once, for people who have no project yet. */
import { Clip } from "./clip.js";

let clip: Clip | undefined;
let begun = false;

export function showTour(show: boolean, french: boolean) {
  const tour = document.getElementById("tour")!;
  tour.hidden = !show;
  if (!show) return clip?.stop();
  if (!clip) {
    clip = new Clip();
    tour.append(clip.root);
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
