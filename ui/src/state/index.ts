import { refreshSettings } from "./prefs";
// Delt tilstand. Innholdet eies av Rust; her ligger en kopi og valgene for visningen. Dette er
// fasaden: kallerne importerer herfra, og delene ligger i `content.ts` (signalene), `snapshot.ts`
// (henting), `change.ts` og `drag.ts` (endringer og dra-bevegelser), `animation.ts` (glidere) og
// `recovery.ts` (motoren stopper).
import { api } from "../backend/api";
import { pauseAll } from "./animation";
import { change } from "./change";

// Bare `snapshot.ts` skriver innholdet; resten leser.
export {
  objects,
  casRows,
  documentState,
  revision,
  drawRevision,
  taskList,
  setTaskList,
  subtasks,
  shelves,
} from "./content";
export { fail } from "./fail";
export { drawingHeld, holdDrawing, releaseDrawing } from "./held";
export { beforeRows, calmRevision, followTasks, refresh, showShelves } from "./snapshot";
export { change, latest } from "./change";
export { dragSender, newGesture, release } from "./drag";
export { pause, pauseAll, play, playing, stopAnimations } from "./animation";
export { followingEngine, onEngineRestart } from "./recovery";

export function undo() {
  pauseAll();
  void change(api.undo(), () => refreshSettings("undo"));
}

export function redo() {
  pauseAll();
  void change(api.redo(), () => refreshSettings("redo"));
}
