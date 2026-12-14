// Kommandoene for animasjonseksport (crates/skolecas-api/src/render/animate.rs).
import type { Viewport } from "./api";
import { call } from "./transport";
import type { Animatable, AnimationRequest, Progress } from "../generated/dto";
export type { Animatable, AnimationRequest, Progress };

export const animationApi = {
  objects: (viewport: Viewport) => call("anim_objects", { viewport }),
  start: (request: AnimationRequest) => call("anim_start", { request }),
  step: () => call("anim_step"),
  cancel: () => call("anim_cancel"),
  save: () => call("anim_save"),
};
